use crate::assets::Library;
use crate::session::{GameMsg, Session, Wish};
use crate::soldiers::Soldier;
use crate::view::MainCam;
use crate::{Screen, Typing};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::UiTransform;
use shared::net::*;
use shared::*;

pub const ALPHA: Color = Color::srgb(0.52, 0.74, 0.42);
pub const BRAVO: Color = Color::srgb(0.93, 0.62, 0.3);
pub const INK: Color = Color::srgba(0.04, 0.05, 0.05, 0.72);
pub const PAPER: Color = Color::srgb(0.93, 0.92, 0.87);
pub const DIM: Color = Color::srgb(0.66, 0.66, 0.6);
pub const RED: Color = Color::srgb(0.9, 0.24, 0.18);
pub fn team_color(t: Team) -> Color {
    if t == Team::Alpha { ALPHA } else { BRAVO }
}

#[derive(Component)]
pub struct HudRoot;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum T {
    Hp, Ammo, Reserve, Weapon, Frags, Timer, ScoreA, ScoreB, Center, Sub, Net, Hint, Say,
}
#[derive(Component)]
pub struct HpBar;
#[derive(Component)]
pub struct Cross(usize);
#[derive(Component)]
pub struct Dot;
#[derive(Component)]
pub struct ScopeUi;
#[derive(Component)]
pub struct HitMark;
#[derive(Component)]
pub struct HurtMark(usize);
#[derive(Component)]
pub struct Vignette;
#[derive(Component)]
pub struct Feed;
#[derive(Component)]
pub struct ChatLog;
#[derive(Component)]
pub struct Expire(f32);
#[derive(Component)]
pub struct Board;
#[derive(Component)]
pub struct LoadoutUi;
#[derive(Component)]
pub struct Blip(usize);
#[derive(Component)]
pub struct Tag(usize);

#[derive(Resource, Default)]
pub struct HudState {
    hit: f32,
    hit_kill: bool,
    hurt: [(f32, Vec3); 4],
    center: (f32, String, String),
    pain: f32,
}

pub fn abs() -> Node {
    Node { position_type: PositionType::Absolute, ..default() }
}
fn label(p: &mut ChildSpawnerCommands, lib: &Library, t: T, size: f32, c: Color, big: bool) {
    p.spawn((t, Text::new(""), if big { lib.title(size) } else { lib.text(size) }, TextColor(c)));
}
const MAP_W: f32 = 198.0;
const MAP_H: f32 = 150.0;

pub fn spawn(mut commands: Commands, lib: Res<Library>) {
    commands.insert_resource(HudState::default());
    commands.spawn((HudRoot, Node { width: percent(100), height: percent(100), ..default() }, GlobalZIndex(1))).with_children(|root| {
        // scope ng LR-7
        root.spawn((ScopeUi, Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, ..abs() }, Visibility::Hidden)).with_children(|p| {
            let black = BackgroundColor(Color::BLACK);
            p.spawn((Node { flex_grow: 1.0, height: percent(100), ..default() }, black));
            p.spawn(Node { height: percent(100), aspect_ratio: Some(1.0), overflow: Overflow::clip(), ..default() }).with_children(|p| {
                p.spawn((Node { left: percent(-30), top: percent(-30), width: percent(160), height: percent(160), border: UiRect::all(percent(31)), border_radius: BorderRadius::all(percent(50)), ..abs() }, BorderColor::all(Color::BLACK)));
                p.spawn((Node { left: percent(50), top: px(0), width: px(1.5), height: percent(100), ..abs() }, black));
                p.spawn((Node { top: percent(50), left: px(0), height: px(1.5), width: percent(100), ..abs() }, black));
                for k in 1..4 {
                    p.spawn((Node { top: percent(50.0 + 5.0 * k as f32), left: percent(48.5), height: px(1.5), width: percent(3), ..abs() }, black));
                }
            });
            p.spawn((Node { flex_grow: 1.0, height: percent(100), ..default() }, black));
        });
        root.spawn((Vignette, Node { width: percent(100), height: percent(100), ..abs() }, ImageNode { color: Color::NONE, image: lib.vignette.clone(), image_mode: NodeImageMode::Stretch, ..default() }));
        // crosshair
        for k in 0..4 {
            let (w, h) = if k < 2 { (9.0, 2.0) } else { (2.0, 9.0) };
            root.spawn((Cross(k), Node { width: px(w), height: px(h), left: percent(50), top: percent(50), ..abs() }, BackgroundColor(Color::srgba(0.75, 1.0, 0.6, 0.9)), Outline { width: px(1), offset: px(0), color: Color::srgba(0.0, 0.0, 0.0, 0.45) }));
        }
        root.spawn((Dot, Node { width: px(5), height: px(5), left: percent(50), top: percent(50), margin: UiRect { left: px(-2.5), top: px(-2.5), ..default() }, border_radius: BorderRadius::all(px(3)), ..abs() }, BackgroundColor(Color::srgb(1.0, 0.15, 0.1)), Visibility::Hidden));
        root.spawn((HitMark, Node { left: percent(50), top: percent(50), width: px(0), height: px(0), ..abs() }, Visibility::Hidden)).with_children(|p| {
            for (x, y, r) in [(-9.0, -9.0, 0.785f32), (9.0, -9.0, -0.785), (-9.0, 9.0, -0.785), (9.0, 9.0, 0.785)] {
                p.spawn((Node { left: px(x - 5.0), top: px(y - 1.0), width: px(10), height: px(2), ..abs() }, BackgroundColor(Color::WHITE), UiTransform::from_rotation(Rot2::radians(r))));
            }
        });
        for k in 0..4 {
            root.spawn((HurtMark(k), Node { left: percent(50), top: percent(50), width: px(0), height: px(0), ..abs() }, UiTransform::IDENTITY, Visibility::Hidden)).with_children(|p| {
                p.spawn((Node { left: px(-45), top: px(-150), width: px(90), height: px(7), border_radius: BorderRadius::all(px(4)), ..abs() }, BackgroundColor(RED)));
            });
        }
        // pangalan ng kakampi
        for k in 0..MAX_PLAYERS {
            root.spawn((Tag(k), Text::new(""), lib.text(13.0), TextColor(ALPHA), TextShadow { offset: Vec2::ONE, color: Color::BLACK }, abs(), Visibility::Hidden));
        }
        // radar
        root.spawn((Node { left: px(18), top: px(18), width: px(MAP_W), height: px(MAP_H), ..abs() }, ImageNode::new(lib.minimap.clone()))).with_children(|p| {
            for k in 0..MAX_PLAYERS {
                p.spawn((Blip(k), Node { width: px(7), height: px(7), border_radius: BorderRadius::all(px(4)), ..abs() }, BackgroundColor(ALPHA), Visibility::Hidden));
            }
            p.spawn((Blip(99), Node { width: px(10), height: px(10), justify_content: JustifyContent::Center, ..abs() }, UiTransform::IDENTITY, Visibility::Hidden)).with_children(|p| {
                p.spawn((Node { width: px(9), height: px(9), border_radius: BorderRadius::all(px(5)), ..abs() }, BackgroundColor(PAPER)));
                p.spawn((Node { top: px(-6), left: px(3), width: px(3), height: px(8), ..abs() }, BackgroundColor(PAPER)));
            });
        });
        // score
        root.spawn(Node { width: percent(100), top: px(14), justify_content: JustifyContent::Center, ..abs() }).with_children(|p| {
            p.spawn((Node { align_items: AlignItems::Center, column_gap: px(18), padding: UiRect::axes(px(16), px(4)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((Text::new("ALPHA"), lib.text(14.0), TextColor(ALPHA)));
                label(p, &lib, T::ScoreA, 30.0, ALPHA, true);
                p.spawn(Node { min_width: px(62), justify_content: JustifyContent::Center, ..default() }).with_children(|p| label(p, &lib, T::Timer, 22.0, PAPER, true));
                label(p, &lib, T::ScoreB, 30.0, BRAVO, true);
                p.spawn((Text::new("BRAVO"), lib.text(14.0), TextColor(BRAVO)));
            });
        });
        // buhay
        root.spawn((Node { left: px(22), bottom: px(20), align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(14), px(6)), border_radius: BorderRadius::all(px(3)), ..abs() }, BackgroundColor(INK))).with_children(|p| {
            p.spawn((Text::new("HP"), lib.text(16.0), TextColor(DIM)));
            p.spawn(Node { min_width: px(58), ..default() }).with_children(|p| label(p, &lib, T::Hp, 38.0, PAPER, true));
            p.spawn((Node { width: px(150), height: px(9), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)))).with_children(|p| {
                p.spawn((HpBar, Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(PAPER)));
            });
        });
        // bala
        root.spawn((Node { right: px(22), bottom: px(20), align_items: AlignItems::End, column_gap: px(14), padding: UiRect::axes(px(16), px(6)), border_radius: BorderRadius::all(px(3)), ..abs() }, BackgroundColor(INK))).with_children(|p| {
            p.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, padding: UiRect::bottom(px(5)), ..default() }).with_children(|p| {
                label(p, &lib, T::Weapon, 18.0, PAPER, false);
                label(p, &lib, T::Frags, 14.0, DIM, false);
            });
            label(p, &lib, T::Ammo, 44.0, PAPER, true);
            p.spawn(Node { padding: UiRect::bottom(px(5)), ..default() }).with_children(|p| label(p, &lib, T::Reserve, 22.0, DIM, true));
        });
        root.spawn((Feed, Node { right: px(18), top: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(4), ..abs() }));
        root.spawn(Node { left: px(22), bottom: px(92), flex_direction: FlexDirection::Column, row_gap: px(3), max_width: px(460), ..abs() }).with_children(|p| {
            p.spawn((ChatLog, Node { flex_direction: FlexDirection::Column, row_gap: px(3), ..default() }));
            label(p, &lib, T::Say, 16.0, PAPER, false);
        });
        root.spawn(Node { width: percent(100), top: percent(63), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..abs() }).with_children(|p| {
            p.spawn((T::Center, Text::new(""), lib.title(32.0), TextColor(PAPER), TextShadow { offset: Vec2::splat(2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.7) }));
            p.spawn((T::Sub, Text::new(""), lib.text(17.0), TextColor(PAPER), TextShadow { offset: Vec2::ONE, color: Color::BLACK }));
        });
        root.spawn(Node { left: px(20), top: px(174), ..abs() }).with_children(|p| label(p, &lib, T::Net, 12.0, DIM, false));
        root.spawn(Node { width: percent(100), bottom: px(12), justify_content: JustifyContent::Center, ..abs() }).with_children(|p| label(p, &lib, T::Hint, 13.0, DIM, false));
        // loadout
        root.spawn((LoadoutUi, Node { width: percent(100), top: percent(24), justify_content: JustifyContent::Center, ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::all(px(18)), row_gap: px(9), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((Text::new("PUMILI NG BARIL"), lib.title(24.0), TextColor(PAPER)));
                for (n, (w, d)) in WeaponId::PRIMARIES.iter().zip(["Balanse, mabilis bumaril", "Malakas, mataas ang recoil", "Mabilis gumalaw, malapitan", "Sniper, isang bala bawat putok"]).enumerate() {
                    p.spawn(Node { column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                        p.spawn((Text::new(format!("{}", n + 1)), lib.title(20.0), TextColor(ALPHA)));
                        p.spawn(Node { min_width: px(60), ..default() }).with_children(|p| { p.spawn((Text::new(w.stats().name), lib.title(20.0), TextColor(PAPER))); });
                        p.spawn((Text::new(d), lib.text(15.0), TextColor(DIM)));
                    });
                }
            });
        });
        root.spawn((Board, Node { width: percent(100), top: px(90), justify_content: JustifyContent::Center, column_gap: px(14), ..abs() }, Visibility::Hidden));
    });
}

pub fn events(mut commands: Commands, mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, lib: Res<Library>, mut h: ResMut<HudState>, feed: Query<Entity, With<Feed>>, log: Query<Entity, With<ChatLog>>, mut sfx: crate::fx::Sfx, mut was: Local<Option<Phase>>) {
    let Some(s) = session else {
        msgs.clear();
        *was = None;
        return;
    };
    for m in msgs.read() {
        let GameMsg::Net(m) = m else { continue };
        match m {
            ServerMsg::Kill { killer, victim, weapon, head } => {
                let col = |id: u8| s.roster.get(&id).map_or(PAPER, |p| team_color(p.team));
                if let Ok(f) = feed.single() {
                    let mine = *killer == s.id || Some(*victim) == s.id;
                    commands.entity(f).with_children(|p| {
                        p.spawn((Expire(6.0), Node { column_gap: px(9), padding: UiRect::axes(px(9), px(3)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK), BorderColor::all(if mine { PAPER } else { Color::NONE }))).with_children(|p| {
                            if let Some(k) = killer.filter(|k| k != victim) {
                                p.spawn((Text::new(s.name(k)), lib.text(14.0), TextColor(col(k))));
                            }
                            p.spawn((Text::new(weapon.stats().name), lib.text(14.0), TextColor(DIM)));
                            if *head {
                                p.spawn((Text::new("HEADSHOT"), lib.text(14.0), TextColor(RED)));
                            }
                            p.spawn((Text::new(s.name(*victim)), lib.text(14.0), TextColor(col(*victim))));
                        });
                    });
                }
                if *killer == s.id && Some(*victim) != s.id {
                    h.center = (1.8, if *head { "HEADSHOT".into() } else { "ENEMY DOWN".into() }, s.name(*victim).to_string());
                } else if Some(*victim) == s.id {
                    let by = killer.filter(|k| Some(*k) != s.id).map_or("Sarili mong granada".to_string(), |k| format!("{} ({})", s.name(k), weapon.stats().name));
                    h.center = (4.0, "PATAY KA".into(), by);
                }
            }
            ServerMsg::Spawned { id } if Some(*id) == s.id && s.phase == Phase::Playing && h.center.1 == "PATAY KA" => h.center.0 = 0.0,
            ServerMsg::Hit { killed, .. } => {
                h.hit = 0.16;
                h.hit_kill = *killed;
            }
            ServerMsg::Hurt { from, damage } => {
                let k = (0..4).min_by(|a, b| h.hurt[*a].0.total_cmp(&h.hurt[*b].0)).unwrap();
                h.hurt[k] = (1.0, *from);
                h.pain = (h.pain + *damage as f32 / 60.0).min(1.0);
            }
            ServerMsg::Chat { from, team, text } => {
                if let Ok(l) = log.single() {
                    commands.entity(l).with_children(|p| {
                        p.spawn((Expire(10.0), Text::new(format!("{from}: ")), lib.text(15.0), TextColor(team_color(*team)), TextShadow { offset: Vec2::ONE, color: Color::BLACK })).with_child((TextSpan::new(text.clone()), lib.text(15.0), TextColor(PAPER)));
                    });
                }
            }
            ServerMsg::Match { phase, .. } => {
                if *was != Some(*phase) {
                    match phase {
                        Phase::Playing => {
                            sfx.play("start", 0.7, None);
                            h.center = (3.0, "TEAM DEATHMATCH".into(), format!("Unang team na maka-{} kills ang panalo", s.goal));
                        }
                        Phase::Ended(w) => {
                            let win = *w == Some(s.team());
                            sfx.play(if win { "win" } else { "lose" }, 0.8, None);
                            h.center = (10.0, if win { "PANALO".into() } else if w.is_none() { "TABLA".into() } else { "TALO".into() }, "Magsisimula ang susunod na laban".into());
                        }
                    }
                    *was = Some(*phase);
                }
            }
            _ => {}
        }
    }
}

pub fn expire(mut commands: Commands, time: Res<Time<Real>>, mut q: Query<(Entity, &mut Expire)>, lists: Query<&Children, Or<(With<Feed>, With<ChatLog>)>>) {
    for l in &lists {
        for e in l.iter().take(l.len().saturating_sub(6)) {
            commands.entity(e).try_despawn();
        }
    }
    for (e, mut x) in &mut q {
        x.0 -= time.delta_secs();
        if x.0 < 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

pub fn texts(session: Option<Res<Session>>, mut h: ResMut<HudState>, time: Res<Time>, typing: Res<Typing>, mut q: Query<(&T, &mut Text, &mut TextColor)>, mut bar: Query<(&mut Node, &mut BackgroundColor), With<HpBar>>, mut fps: Local<f32>) {
    let Some(s) = session else { return };
    h.center.0 -= time.delta_secs();
    *fps += (1.0 / time.delta_secs().max(1e-4) - *fps) * 0.05;
    let me = s.me;
    for (t, mut text, mut c) in &mut q {
        let mut color = None;
        let v = match t {
            T::Hp => {
                color = Some(if s.hp <= 30 { RED } else { PAPER });
                s.hp.to_string()
            }
            T::Ammo => match me {
                Some(m) if m.weapon().stats().mag > 0 => {
                    let n = m.ammo[m.slot as usize];
                    color = Some(if n * 4 <= m.weapon().stats().mag && m.slot < 2 { RED } else { PAPER });
                    n.to_string()
                }
                _ => "-".into(),
            },
            T::Reserve => me.filter(|m| m.weapon().stats().mag > 0).map_or(String::new(), |m| m.reserve[m.slot as usize].to_string()),
            T::Weapon => me.map_or(String::new(), |m| if m.reload > 0.0 && m.slot < 2 { "RELOADING".into() } else { m.weapon().stats().name.into() }),
            T::Frags => me.map_or(String::new(), |m| format!("Granada {}", m.ammo[3] + m.reserve[3])),
            T::Timer => format!("{}:{:02}", s.left / 60, s.left % 60),
            T::ScoreA => s.score[0].to_string(),
            T::ScoreB => s.score[1].to_string(),
            T::Center => if h.center.0 > 0.0 { h.center.1.clone() } else { String::new() },
            T::Sub => {
                if me.is_none() && s.id.is_some() && s.phase == Phase::Playing {
                    let left = (4.0 - s.dead_for).max(0.0).ceil();
                    let by = if h.center.0 > 0.0 { h.center.2.clone() + "   " } else { String::new() };
                    format!("{by}Babalik ka sa loob ng {left}s")
                } else if h.center.0 > 0.0 {
                    h.center.2.clone()
                } else {
                    String::new()
                }
            }
            T::Net => format!("{:.0} FPS   {} ms   loss {:.0}%", *fps, s.ping(), s.loss() * 100.0),
            T::Hint => "B baril   TAB scores   T chat   ESC menu".into(),
            T::Say => if typing.chat { format!("Sabihin: {}_", typing.text) } else { String::new() },
        };
        if text.0 != v {
            text.0 = v;
        }
        if let Some(k) = color
            && c.0 != k
        {
            c.0 = k;
        }
    }
    if let Ok((mut n, mut c)) = bar.single_mut() {
        n.width = percent(s.hp.min(100) as f32);
        c.0 = if s.hp <= 30 { RED } else { PAPER };
    }
}

#[allow(clippy::type_complexity)]
pub fn marks(
    session: Option<Res<Session>>, wish: Res<Wish>, time: Res<Time>, mut h: ResMut<HudState>, win: Query<&Window>, cam: Query<&Projection, With<MainCam>>,
    mut cross: Query<(&Cross, &mut Node, &mut Visibility)>,
    mut vis: ParamSet<(
        Query<&mut Visibility, (With<Dot>, Without<Cross>)>, Query<&mut Visibility, (With<ScopeUi>, Without<Cross>)>,
        Query<(&mut Visibility, &Children), (With<HitMark>, Without<Cross>)>, Query<(&HurtMark, &mut Visibility, &mut UiTransform, &Children), Without<Cross>>,
    )>,
    mut bg: Query<&mut BackgroundColor>, mut vig: Query<&mut ImageNode, With<Vignette>>,
) {
    let Some(s) = session else { return };
    let dt = time.delta_secs();
    h.hit -= dt;
    h.pain = (h.pain - dt * 1.4).max(0.0);
    let me = s.me;
    let aim = me.map_or(0.0, |m| m.aim);
    let gun = me.map(|m| m.weapon());
    // ang agwat ng crosshair ay ang totoong spread
    let fov = cam.single().ok().and_then(|p| if let Projection::Perspective(p) = p { Some(p.fov) } else { None }).unwrap_or(0.9);
    let height = win.single().map_or(720.0, |w| w.height());
    let gap = me.map_or(0.0, |m| m.spread_deg().to_radians().tan() / (fov / 2.0).tan() * height / 2.0).clamp(3.0, 90.0);
    let show = gun.is_some_and(|g| g != WeaponId::Lr7 && g != WeaponId::Bolo) && aim < 0.5;
    for (c, mut n, mut v) in &mut cross {
        v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        n.margin = match c.0 {
            0 => UiRect { left: px(-gap - 9.0), top: px(-1), ..default() },
            1 => UiRect { left: px(gap), top: px(-1), ..default() },
            2 => UiRect { left: px(-1), top: px(-gap - 9.0), ..default() },
            _ => UiRect { left: px(-1), top: px(gap), ..default() },
        };
    }
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut vis.p0() {
        v.set_if_neq(on(aim > 0.7 && matches!(gun, Some(WeaponId::Ar4 | WeaponId::Sm9)) && me.is_some_and(|m| m.reload == 0.0)));
    }
    for mut v in &mut vis.p1() {
        v.set_if_neq(on(aim > 0.85 && gun == Some(WeaponId::Lr7)));
    }
    let c = if h.hit_kill { RED } else { Color::WHITE };
    for (mut v, kids) in &mut vis.p2() {
        v.set_if_neq(on(h.hit > 0.0));
        for k in kids {
            if let Ok(mut b) = bg.get_mut(*k) {
                b.0 = c;
            }
        }
    }
    let here = me.map_or(Vec3::ZERO, |m| m.pos);
    for (m, mut v, mut t, kids) in &mut vis.p3() {
        let e = &mut h.hurt[m.0];
        e.0 -= dt * 0.8;
        v.set_if_neq(on(e.0 > 0.0));
        let d = e.1 - here;
        t.rotation = Rot2::radians(d.x.atan2(-d.z) + wish.yaw);
        for k in kids {
            if let Ok(mut b) = bg.get_mut(*k) {
                b.0 = RED.with_alpha(e.0.clamp(0.0, 1.0) * 0.85);
            }
        }
    }
    if let Ok(mut b) = vig.single_mut() {
        let low = if me.is_some() && s.hp <= 30 { 0.25 + 0.1 * (time.elapsed_secs() * 5.0).sin() } else { 0.0 };
        b.color = RED.with_alpha((h.pain * 0.26).max(low * 0.8));
    }
}

pub fn radar(session: Option<Res<Session>>, wish: Res<Wish>, mut q: Query<(&Blip, &mut Node, &mut Visibility, &mut UiTransform), Without<Tag>>, mut plain: Query<(&Blip, &mut Node, &mut Visibility), (Without<UiTransform>, Without<Tag>)>) {
    let Some(s) = session else { return };
    let at = |p: Vec3, half: f32| (px((p.x + 33.0) / 66.0 * MAP_W - half), px((p.z + 25.0) / 50.0 * MAP_H - half));
    let mate = |k: usize| s.remotes.get(&(k as u8)).and_then(|r| r.now).filter(|v| v.flags & F_ALIVE != 0 && s.roster.get(&(k as u8)).is_some_and(|p| p.team == s.team()));
    let put = |k: usize, n: &mut Node, v: &mut Mut<Visibility>| {
        let p = if k == 99 { s.me.map(|m| m.pos) } else { mate(k).map(|v| v.pos) };
        v.set_if_neq(if p.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(p) = p {
            (n.left, n.top) = at(p, if k == 99 { 5.0 } else { 3.5 });
        }
    };
    for (b, mut n, mut v, mut t) in &mut q {
        put(b.0, &mut n, &mut v);
        if b.0 == 99 {
            t.rotation = Rot2::radians(-wish.yaw);
        }
    }
    for (b, mut n, mut v) in &mut plain {
        put(b.0, &mut n, &mut v);
    }
}

/// Pangalan sa ulo: laging kita ang kakampi; ang kalaban ay kapag natutukan lang.
pub fn tags(session: Option<Res<Session>>, cam: Query<(&Camera, &GlobalTransform), With<MainCam>>, soldiers: Query<&Soldier>, mut q: Query<(&Tag, &mut Node, &mut Visibility, &mut Text, &mut TextColor)>) {
    let (Some(s), Ok((c, ct))) = (session, cam.single()) else { return };
    let eye = ct.translation();
    let fwd = ct.forward().as_vec3();
    for (t, mut n, mut v, mut text, mut col) in &mut q {
        let id = t.0 as u8;
        let mut show = false;
        if let (Some(r), Some(info), Some(sd)) = (s.remotes.get(&id).and_then(|r| r.now), s.roster.get(&id), soldiers.iter().find(|x| x.id == id))
            && r.flags & F_ALIVE != 0
        {
            let mate = info.team == s.team();
            let aimed = || hit_player(eye, fwd, &Pose { pos: r.pos, yaw: r.yaw, crouch: r.crouch }).is_some_and(|h| s.world.0.raycast(eye, fwd, h.0, true).is_none());
            if (mate || aimed()) && let Ok(p) = c.world_to_viewport(ct, sd.head) {
                show = true;
                let w = info.name.len() as f32 * 3.4;
                (n.left, n.top) = (px(p.x - w), px(p.y - 16.0));
                if text.0 != info.name {
                    text.0 = info.name.clone();
                }
                col.0 = if mate { team_color(info.team).with_alpha(0.85) } else { RED };
            }
        }
        v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

pub fn board(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, session: Option<Res<Session>>, lib: Res<Library>, mut q: Query<(Entity, &mut Visibility), With<Board>>, demo: Option<Res<crate::demo::Demo>>) {
    let (Some(s), Ok((e, mut v))) = (session, q.single_mut()) else { return };
    let show = keys.pressed(KeyCode::Tab) || matches!(s.phase, Phase::Ended(_)) || demo.is_some_and(|d| d.board);
    v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    if !show || !(s.is_changed()) {
        return;
    }
    commands.entity(e).despawn_related::<Children>();
    commands.entity(e).with_children(|p| {
        for t in [Team::Alpha, Team::Bravo] {
            p.spawn((Node { width: px(400), flex_direction: FlexDirection::Column, padding: UiRect::all(px(12)), row_gap: px(3), border: UiRect::top(px(3)), ..default() }, BackgroundColor(Color::srgba(0.03, 0.04, 0.04, 0.86)), BorderColor::all(team_color(t)))).with_children(|p| {
                let row = |p: &mut ChildSpawnerCommands, cells: [String; 4], c: Color, me: bool| {
                    p.spawn((Node { padding: UiRect::axes(px(6), px(2)), ..default() }, BackgroundColor(if me { Color::srgba(1.0, 1.0, 1.0, 0.13) } else { Color::NONE }))).with_children(|p| {
                        for (k, x) in cells.into_iter().enumerate() {
                            p.spawn(Node { width: px(if k == 0 { 190 } else { 58 }), justify_content: if k == 0 { JustifyContent::Start } else { JustifyContent::End }, ..default() }).with_children(|p| { p.spawn((Text::new(x), lib.text(15.0), TextColor(c))); });
                        }
                    });
                };
                p.spawn((Text::new(format!("{}   {}", t.name(), s.score[t.index()])), lib.title(24.0), TextColor(team_color(t))));
                row(p, ["Pangalan".into(), "Kills".into(), "Deaths".into(), "Ping".into()], DIM, false);
                let mut l: Vec<_> = s.roster.values().filter(|p| p.team == t).collect();
                l.sort_by_key(|p| (std::cmp::Reverse(p.kills), p.deaths, p.id));
                for i in l {
                    row(p, [i.name.clone(), i.kills.to_string(), i.deaths.to_string(), if i.bot { "-".into() } else { i.ping.to_string() }], PAPER, Some(i.id) == s.id);
                }
            });
        }
    });
}

pub fn chat_and_loadout(mut keys: MessageReader<KeyboardInput>, btn: Res<ButtonInput<KeyCode>>, mut typing: ResMut<Typing>, session: Option<ResMut<Session>>, mut ui: Query<&mut Visibility, With<LoadoutUi>>, screen: Res<State<Screen>>, mut h: ResMut<HudState>) {
    let Some(mut s) = session else { return };
    if *screen.get() != Screen::Playing || typing.paused {
        keys.clear();
        return;
    }
    if typing.chat {
        for k in keys.read().filter(|k| k.state.is_pressed()) {
            match &k.logical_key {
                Key::Enter => {
                    if !typing.text.trim().is_empty() {
                        s.send(ClientMsg::Chat(typing.text.clone()));
                    }
                    typing.chat = false;
                }
                Key::Escape => typing.chat = false,
                Key::Backspace => drop(typing.text.pop()),
                _ => {
                    if let Some(t) = &k.text
                        && typing.text.len() < 120
                    {
                        typing.text.extend(t.chars().filter(|c| !c.is_control()));
                    }
                }
            }
        }
    } else {
        keys.clear();
        if btn.just_pressed(KeyCode::KeyT) || btn.just_pressed(KeyCode::Enter) {
            typing.chat = true;
            typing.text.clear();
        }
        if btn.just_pressed(KeyCode::KeyB) {
            typing.loadout = !typing.loadout;
        }
        if typing.loadout {
            for (k, w) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4].into_iter().zip(WeaponId::PRIMARIES) {
                if btn.just_pressed(k) {
                    s.send(ClientMsg::Loadout(w));
                    typing.loadout = false;
                    h.center = (2.0, w.stats().name.into(), "Hawak mo na ito sa susunod mong pagbalik".into());
                }
            }
        }
    }
    if let Ok(mut v) = ui.single_mut() {
        v.set_if_neq(if typing.loadout { Visibility::Inherited } else { Visibility::Hidden });
    }
}
