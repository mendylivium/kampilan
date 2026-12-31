//! Team Deathmatch, Free for All, Capture Points at Bomb Site sa screen: puntos, oras, mga marka ng A, B at C, bomba, at pagpili ng klase habang patay.
use crate::assets::Library;
use crate::fx::Sfx;
use crate::hud::{BLUE, DIM, GOLD, HudState, INK, PAPER, RED, abs};
use crate::isla::{Isla, Kits, spawn_parts};
use crate::session::{GameMsg, Session};
use crate::settings::Settings;
use crate::view::MainCam;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use shared::net::*;
use shared::*;

#[derive(Component)]
pub struct Tabla;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum L {
    /// Puntos natin at ng kalaban, oras, at paliwanag sa ilalim.
    Us, Them, Time, Note,
    /// A, B, C sa itaas; at ang bar ng pag-agaw.
    Point(u8),
}
#[derive(Component)]
pub struct Bar(u8);
/// Marka sa mundo: 0-2 mga punto o site, 3 ang bomba.
#[derive(Component)]
pub struct Marka(u8);
#[derive(Component)]
pub struct Dulo(u8);
#[derive(Component)]
pub struct Klases;
#[derive(Component)]
pub struct KlaseTxt(u8);
/// Bilog sa lupa.
#[derive(Component)]
pub struct Bilog(u8);
#[derive(Component)]
pub struct Bomb {
    bip: f32,
}

/// Kulay ng isang panig sa mata ko.
fn kulay(s: &Session, team: Option<u8>) -> Color {
    match team {
        None => PAPER,
        Some(t) if t == s.squad() => BLUE,
        _ => RED,
    }
}
pub fn arena(s: &Session) -> Option<&Arena> {
    (!s.laban.laro.royale()).then(|| &s.world.arenas[s.laban.arena as usize % s.world.arenas.len()])
}
/// Sariling panig ba ang umaatake sa Bomb Site?
fn atake(s: &Session) -> bool {
    s.squad() == s.laban.attack
}
/// Puwedeng gawin ngayon sa bomba habang hawak ang F: sulat, at kung nagagawa na.
pub fn bomba(s: &Session) -> Option<&'static str> {
    let (m, a) = (s.me?, arena(s)?);
    if s.laban.laro != Laro::Bomba || m.mode != Mode::Walk || !m.grounded || m.vault.is_some() || s.phase != Phase::Playing || s.laban.frozen(s.now()) {
        return None;
    }
    let b = &s.laban.bomb;
    let flat = |p: Vec3| Vec2::new(p.x - m.pos.x, p.z - m.pos.z).length();
    match b.site {
        None if b.carrier == s.id && a.sites.iter().any(|p| flat(*p) < SITE_R && (p.y - m.pos.y).abs() < 2.5) => Some("Plant the bomb"),
        Some(_) if !atake(s) && b.boom > 0 => {
            let p = unpack_pos(b.pos);
            (flat(p) < DEFUSE_R && (p.y - m.pos.y).abs() < 1.6).then_some("Defuse the bomb")
        }
        _ => None,
    }
}
/// Bar sa gitna habang nagtatanim o nagde-defuse.
pub fn ginagawa(s: &Session) -> Option<(String, f32)> {
    let b = &s.laban.bomb;
    if s.laban.laro != Laro::Bomba || b.user != s.id || s.id.is_none() { return None }
    let (n, t) = if b.site.is_none() { ("Planting", PLANT) } else { ("Defusing", DEFUSE) };
    // tuluy-tuloy ang bar sa pagitan ng mga balita ng server
    let k = (s.laban_age() / t).min(1.0);
    Some((format!("{n}  {:.1}s", (1.0 - k) * t), k))
}

pub fn spawn(root: &mut ChildSpawnerCommands, lib: &Library) {
    let sh = TextShadow { offset: Vec2::ONE, color: Color::BLACK };
    root.spawn((Tabla, Node { width: percent(100), top: px(50), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(5), ..abs() }, Visibility::Hidden)).with_children(|p| {
        p.spawn(Node { column_gap: px(4), align_items: AlignItems::Center, ..default() }).with_children(|p| {
            for (l, w, c) in [(L::Us, 74.0, BLUE), (L::Time, 92.0, PAPER), (L::Them, 74.0, RED)] {
                p.spawn((Node { width: px(w), height: px(38), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::bottom(px(3)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK), BorderColor::all(if l == L::Time { Color::NONE } else { c }))).with_children(|p| {
                    p.spawn((l, Text::new(""), lib.title(if l == L::Time { 22.0 } else { 26.0 }), TextColor(PAPER)));
                });
            }
        });
        p.spawn(Node { column_gap: px(8), ..default() }).with_children(|p| {
            for k in 0..3u8 {
                p.spawn((Node { width: px(34), height: px(34), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() }, BackgroundColor(INK), BorderColor::all(PAPER))).with_children(|p| {
                    p.spawn((Bar(k), Node { left: px(0), bottom: px(0), width: percent(100), height: percent(0), ..abs() }, BackgroundColor(Color::NONE)));
                    p.spawn((L::Point(k), Text::new(["A", "B", "C"][k as usize]), lib.title(19.0), TextColor(PAPER), sh));
                });
            }
        });
        p.spawn((L::Note, Text::new(""), lib.text(14.0), TextColor(PAPER), sh));
    });
    for k in 0..4u8 {
        root.spawn((Marka(k), Node { width: px(56), margin: UiRect { left: px(-28), top: px(-40), ..default() }, flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Dulo(k), Node { width: px(26), height: px(26), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(if k == 3 { 13 } else { 4 })), ..default() }, BackgroundColor(INK), BorderColor::all(PAPER))).with_children(|p| {
                p.spawn((Text::new(["A", "B", "C", "!"][k as usize]), lib.title(15.0), TextColor(PAPER)));
            });
            p.spawn((Text::new(""), lib.text(12.0), TextColor(PAPER), sh));
        });
    }
    // klase habang naghihintay ng pagbalik
    root.spawn((Klases, Node { width: percent(100), bottom: px(74), justify_content: JustifyContent::Center, column_gap: px(6), ..abs() }, Visibility::Hidden)).with_children(|p| {
        for (k, c) in KLASE.iter().enumerate() {
            p.spawn((KlaseTxt(k as u8), Node { width: px(104), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::axes(px(4), px(6)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK), BorderColor::all(Color::NONE))).with_children(|p| {
                p.spawn((Text::new((k + 1).to_string()), lib.title(15.0), TextColor(GOLD)));
                p.spawn((Text::new(c.0), lib.text(15.0), TextColor(PAPER)));
                p.spawn((Text::new(c.1.stats().name), lib.text(12.0), TextColor(DIM)));
            });
        }
    });
}

fn clock(s: f32) -> String {
    let s = s.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

#[allow(clippy::type_complexity)]
pub fn show(
    session: Option<Res<Session>>, set: Res<Settings>, mut q: Query<(&L, &mut Text, &mut TextColor)>,
    mut vis: ParamSet<(Query<&mut Visibility, With<Tabla>>, Query<&mut Visibility, With<Klases>>)>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor, &ChildOf)>, mut frames: Query<(&mut BorderColor, &mut Node), (Without<Bar>, Without<KlaseTxt>)>, mut cards: Query<(&KlaseTxt, &mut BorderColor)>,
) {
    let Some(s) = session else { return };
    let l = s.laban;
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    let live = !l.laro.royale() && s.phase != Phase::Lobby;
    for mut v in &mut vis.p0() { v.set_if_neq(on(live)); }
    let wait = live && s.me.is_none() && s.phase == Phase::Playing;
    for mut v in &mut vis.p1() { v.set_if_neq(on(wait)); }
    if !live { return }
    for (k, mut b) in &mut cards { b.set_if_neq(BorderColor::all(if set.klase == k.0 { GOLD } else { Color::NONE })); }
    let me = s.squad().min(1) as usize;
    let mine = s.id.and_then(|i| s.roster.get(&i)).map_or(0, |p| p.kills);
    let best = s.roster.values().filter(|p| Some(p.id) != s.id).map(|p| p.kills).max().unwrap_or(0);
    let left = (l.end as f32 - s.now()) * DT;
    for (t, mut text, mut c) in &mut q {
        let (v, col) = match t {
            L::Us => (if l.laro == Laro::Ffa { mine } else { l.score[me] }.to_string(), PAPER),
            L::Them => (if l.laro == Laro::Ffa { best } else { l.score[1 - me] }.to_string(), PAPER),
            L::Time => match s.phase {
                Phase::Ended(_) => ("-".into(), DIM),
                _ if l.frozen(s.now()) => (clock((l.freeze as f32 - s.now()) * DT), GOLD),
                _ if l.bomb.site.is_some() => (clock(left), RED),
                _ => (clock(left), if left < 20.0 { RED } else { PAPER }),
            },
            L::Note => (match l.laro {
                Laro::Bomba => format!("Round {}   {}", l.round, if l.bomb.site.is_some() { if atake(&s) { "Protect the bomb" } else { "Defuse the bomb!" } } else if atake(&s) { if l.bomb.carrier == s.id { "You have the bomb: plant it at A or B" } else { "Attack: plant the bomb at A or B" } } else { "Defend A and B" }),
                Laro::Ffa => format!("First to {} kills", l.laro.goal()),
                Laro::Tdm => format!("First to {} kills", l.laro.goal()),
                _ => format!("First to {}   Hold A, B and C", l.laro.goal()),
            }, PAPER.with_alpha(0.85)),
            L::Point(_) => continue,
        };
        if text.0 != v { text.0 = v; }
        if c.0 != col { c.0 = col; }
    }
    for (b, mut n, mut bg, up) in &mut bars {
        let p = l.points[b.0 as usize];
        n.height = percent(p.k as f32);
        bg.0 = kulay(&s, p.by).with_alpha(0.55);
        if let Ok((mut c, mut n)) = frames.get_mut(up.0) {
            c.set_if_neq(BorderColor::all(if p.owner.is_some() { kulay(&s, p.owner) } else { DIM }));
            let d = if l.laro == Laro::Abc { Display::Flex } else { Display::None };
            if n.display != d { n.display = d; }
        }
    }
}

/// Mga marka ng layunin sa mundo; nakadikit sa gilid ng screen kapag wala sa harap.
#[allow(clippy::type_complexity)]
pub fn marka(
    session: Option<Res<Session>>, win: Query<&Window>, scale: Res<UiScale>, cam: Query<(&Camera, &GlobalTransform), With<MainCam>>, mut q: Query<(&Marka, &mut Node, &mut Visibility, &Children)>,
    mut tips: Query<(&mut BorderColor, &Dulo)>, mut texts: Query<&mut Text>,
) {
    let (Some(s), Ok((c, ct)), Ok(w)) = (session, cam.single(), win.single()) else { return };
    let l = s.laban;
    let Some(a) = arena(&s).filter(|_| s.phase == Phase::Playing) else {
        for (_, _, mut v, _) in &mut q { v.set_if_neq(Visibility::Hidden); }
        return;
    };
    let eye = ct.translation();
    let (sw, sh) = (w.width() / scale.0, w.height() / scale.0);
    for (m, mut n, mut v, kids) in &mut q {
        let k = m.0 as usize;
        let at = match l.laro {
            Laro::Abc if k < 3 => Some((a.points[k] + Vec3::Y * 2.6, kulay(&s, l.points[k].owner))),
            Laro::Bomba if k < 2 && l.bomb.site.is_none() => Some((a.sites[k] + Vec3::Y * 2.2, if atake(&s) { GOLD } else { BLUE })),
            // ang bomba: laging alam ng umaatake; ng nagtatanggol kapag nakatanim na
            Laro::Bomba if k == 3 && (l.bomb.site.is_some() && l.bomb.boom > 0 || atake(&s) && l.bomb.carrier != s.id) => {
                let p = l.bomb.carrier.and_then(|c| s.remotes.get(&c)).and_then(|r| r.now).map_or(unpack_pos(l.bomb.pos), |v| v.pos);
                Some((p + Vec3::Y * if l.bomb.carrier.is_some() { 2.3 } else { 0.7 }, if l.bomb.site.is_some() { RED } else { GOLD }))
            }
            _ => None,
        };
        let Some((at, col)) = at else { v.set_if_neq(Visibility::Hidden); continue };
        let ndc = c.world_to_ndc(ct, at).unwrap_or(Vec3::ZERO);
        let front = (at - eye).dot(ct.forward().as_vec3()) > 0.2;
        let mut p = Vec2::new(ndc.x, -ndc.y);
        if !front { p = Vec2::new(-p.x, 0.9) }
        // eksaktong nasa tabi ng camera: walang hanggan ang sagot, at bumabagsak ang UI ng Bevy sa hindi numero
        if !p.is_finite() {
            v.set_if_neq(Visibility::Hidden);
            continue;
        }
        p = p.clamp(Vec2::splat(-1e4), Vec2::splat(1e4));
        let m_ = p.x.abs().max(p.y.abs()) / 0.9;
        if m_ > 1.0 { p /= m_ }
        // huwag takpan ang mga puntos sa itaas
        p.y = p.y.max(-0.56);
        v.set_if_neq(Visibility::Inherited);
        let p = Vec2::new((p.x * 0.5 + 0.5) * sw, (p.y * 0.5 + 0.5) * sh);
        if p.is_finite() { (n.left, n.top) = (px(p.x), px(p.y)); }
        for k in kids {
            if let Ok((mut b, _)) = tips.get_mut(*k) { b.set_if_neq(BorderColor::all(col)); }
            if let Ok(mut t) = texts.get_mut(*k) {
                let x = format!("{:.0} m", at.distance(eye));
                if t.0 != x { t.0 = x; }
            }
        }
    }
}

/// Balita ng laban: mga agaw, round at bomba.
pub fn balita(mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, mut h: ResMut<HudState>, mut sfx: Sfx, mut old: Local<Option<Laban>>, mut set: ResMut<Settings>, keys: Res<ButtonInput<KeyCode>>, typing: Res<crate::Typing>) {
    let Some(s) = session else {
        msgs.clear();
        *old = None;
        return;
    };
    // pagpili ng klase habang patay
    if arena(&s).is_some() && s.me.is_none() && !typing.chat && !typing.paused {
        let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8];
        if let Some(k) = digits.iter().position(|k| keys.just_pressed(*k)) {
            set.klase = k as u8;
            sfx.play("ui", 0.7, None);
        }
    }
    for m in msgs.read() {
        let GameMsg::Net(m) = m else { continue };
        match m {
            ServerMsg::Laban(l) if !l.laro.royale() => {
                if let Some(o) = old.filter(|o| o.laro == l.laro) {
                    for k in 0..3 {
                        if l.points[k].owner != o.points[k].owner && let Some(t) = l.points[k].owner {
                            let us = t == s.squad();
                            sfx.play(if us { "pick" } else { "alarm" }, if us { 0.8 } else { 0.25 }, None);
                            h.sabihin(2.4, format!("{} {}", ["A", "B", "C"][k], if us { "CAPTURED" } else { "LOST" }), if us { "Your team holds it".into() } else { "Take it back".into() });
                        }
                    }
                    if l.bomb.site.is_some() && o.bomb.site.is_none() {
                        sfx.play("alarm", 0.4, None);
                        h.sabihin(3.0, "BOMB PLANTED".into(), format!("Site {}   {} seconds", ["A", "B"][l.bomb.site.unwrap_or(0) as usize & 1], BOMB_FUSE));
                    }
                    if l.round != o.round || l.laro == Laro::Bomba && o.freeze != l.freeze {
                        sfx.play("start", 0.5, None);
                        h.sabihin(4.0, format!("ROUND {}", l.round), if atake(&s) { "You are attacking. Plant the bomb at A or B".into() } else { "You are defending. Hold A and B".into() });
                    }
                    if l.bomb.carrier == s.id && o.bomb.carrier != s.id && l.round == o.round && s.id.is_some() {
                        sfx.play("pick", 0.7, None);
                        h.sabihin(2.5, "YOU HAVE THE BOMB".into(), "Take it to A or B and hold F".into());
                    }
                }
                *old = Some(*l);
            }
            ServerMsg::Round { win, why } => {
                let us = *win == s.squad();
                sfx.play(if us { "win" } else { "lose" }, 0.6, None);
                let how = match why {
                    Dahilan::Ubos => if us { "Enemy team eliminated" } else { "Your team was eliminated" },
                    Dahilan::Oras => "Time ran out",
                    Dahilan::Sumabog => "The bomb exploded",
                    Dahilan::Defused => "The bomb was defused",
                };
                h.sabihin(5.0, if us { "ROUND WON" } else { "ROUND LOST" }.into(), how.into());
            }
            _ => {}
        }
    }
}
/// Bilog sa lupa ng mga punto at site, at ang bomba mismo.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn mundo(
    mut commands: Commands, session: Option<Res<Session>>, isla: Res<Isla>, lib: Res<Library>, kits: Res<Kits>, time: Res<Time>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut sfx: Sfx,
    mut rings: Query<(&Bilog, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), Without<Bomb>>, mut bomb: Query<(&mut Bomb, &mut Transform, &mut Visibility)>,
) {
    if !kits.ready() { return }
    let live = session.as_ref().filter(|s| s.phase == Phase::Playing).and_then(|s| Some((s, arena(s)?)));
    if rings.is_empty() {
        if live.is_none() { return }
        for k in 0..3u8 {
            // singsing na may bahagyang laman; sumusunod sa patag na lupa ng maliliit na mapa
            let ring = meshes.add(Annulus::new(0.955, 1.0).mesh().resolution(72).build().rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)));
            let m = mats.add(StandardMaterial { base_color: Color::WHITE.with_alpha(0.8), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
            commands.spawn((Bilog(k), Mesh3d(ring), MeshMaterial3d(m), NotShadowCaster, NotShadowReceiver, Transform::default(), Visibility::Hidden));
        }
        let e = commands.spawn((Bomb { bip: 0.0 }, Transform::default(), Visibility::Hidden)).id();
        spawn_parts(&mut commands, &lib, &kits, "c4_lo", e, 0);
        return;
    }
    for (b, mut t, mut v, m) in &mut rings {
        let k = b.0 as usize;
        let at = live.as_ref().and_then(|(s, a)| match s.laban.laro {
            Laro::Abc => Some((a.points[k], POINT_R, kulay(s, s.laban.points[k].owner))),
            Laro::Bomba if k < 2 => Some((a.sites[k], SITE_R, if atake(s) { GOLD } else { BLUE })),
            _ => None,
        });
        v.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((p, r, c)) = at {
            let y = isla.0.floor(p, 0.2, p.y + 0.6);
            *t = Transform::from_translation(p.with_y(y + 0.05)).with_scale(Vec3::new(r, 1.0, r));
            let c = c.with_alpha(0.75);
            if mats.get(&m.0).is_some_and(|x| x.base_color != c) && let Some(mut x) = mats.get_mut(&m.0) { x.base_color = c; }
        }
    }
    if let Ok((mut b, mut t, mut v)) = bomb.single_mut() {
        let l = live.as_ref().filter(|(s, _)| s.laban.laro == Laro::Bomba && s.laban.bomb.carrier.is_none()).map(|(s, _)| (s.laban.bomb, s.now()));
        let shown = l.is_some_and(|(l, now)| l.site.is_none() || l.boom == 0 || now < l.boom as f32);
        v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((l, now)) = l.filter(|_| shown) {
            let p = unpack_pos(l.pos);
            *t = Transform::from_translation(p + Vec3::Y * 0.05).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)).with_scale(Vec3::splat(2.6));
            if l.site.is_some() && l.boom > 0 {
                // pabilis nang pabilis ang bip
                let left = (l.boom as f32 - now) * DT;
                b.bip -= time.delta_secs();
                if b.bip <= 0.0 {
                    b.bip = (left / 30.0).clamp(0.10, 1.0);
                    sfx.far("bip", 1.3, p, 16.0);
                }
            }
        }
    }
}
