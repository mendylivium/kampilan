//! Team Deathmatch, Free for All, Capture Points, Bomb Site at Invasion sa screen: puntos, oras, mga marka ng A, B at C, bomba, at pagpili ng klase habang patay.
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
/// Titik sa loob ng marka.
#[derive(Component)]
pub struct Titik(u8);
/// Pagpili ng lugar ng pagbalik sa Invasion.
#[derive(Component)]
pub struct Saan;
/// Isang lugar na puwedeng piliin; LUGAR = kahit saan.
#[derive(Component)]
pub struct SaanTxt(u8);
/// Poste at tela ng bandila sa bawat lugar.
#[derive(Component)]
pub struct Bandila;
#[derive(Component)]
pub struct Tela(u8);
/// Hangganan ng lugar, sumusunod sa lupa.
#[derive(Component)]
pub struct Gilid(u8);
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
pub fn kulay(s: &Session, team: Option<u8>) -> Color {
    match team {
        None => PAPER,
        Some(t) if t == s.squad() => BLUE,
        _ => RED,
    }
}
pub fn arena(s: &Session) -> Option<&Arena> {
    (!s.laban.laro.malaki()).then(|| &s.world.arenas[s.laban.arena as usize % s.world.arenas.len()])
}
pub const TITIK: [&str; LUGAR] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
/// Mga lugar na pinaglalabanan ngayon sa Invasion, para sa unang dalawang kahon at marka.
fn sektor(s: &Session, k: usize) -> Option<usize> {
    let n = s.laban.salakay.sektor as usize * 2 + k;
    (s.laban.laro == Laro::Salakay && k < 2 && n < LUGAR).then_some(n)
}
/// Mga pinaglalabanan: "A Pier and B Resort", o ang isa na lang na natitira.
fn bukas(s: &Session) -> String {
    bukas_ng(&s.laban)
}
fn bukas_ng(l: &Laban) -> String {
    (0..LUGAR).filter(|k| l.salakay.bukas(*k)).map(|k| format!("{} {}", TITIK[k], SUNOD[k])).collect::<Vec<_>>().join(" and ")
}
pub fn utos(s: &Session) -> String {
    if atake(s) { format!("Take {} and hold for 2 minutes", bukas(s)) } else { format!("Hold {}. Lost one? Win it back within 2 minutes", bukas(s)) }
}
/// Sulat sa ilalim ng maliit na mapa: aling lugar ang malapit, at ang palugit.
pub fn kalagayan(s: &Session) -> String {
    let w = s.laban.salakay;
    let mut l = vec![format!("Sector {} of {SEKTOR}", (w.sektor as usize + 1).min(SEKTOR))];
    for k in (0..LUGAR).filter(|k| w.bukas(*k) && w.kandado[*k] > 0) {
        let left = clock((w.kandado[k] as f32 - s.now()) * DT);
        l.push(if atake(s) { format!("{} {} is ours in {left}", TITIK[k], SUNOD[k]) } else { format!("{} {} is lost in {left}", TITIK[k], SUNOD[k]) });
    }
    l.join("\n")
}
/// Sariling panig ba ang umaatake sa Bomb Site at sa Invasion?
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
                p.spawn((Titik(k), Text::new(["A", "B", "C", "!"][k as usize]), lib.title(15.0), TextColor(PAPER)));
            });
            p.spawn((Text::new(""), lib.text(12.0), TextColor(PAPER), sh));
        });
    }
    // saan babalik
    root.spawn((Saan, Node { width: percent(100), bottom: px(166), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6), ..abs() }, Visibility::Hidden)).with_children(|p| {
        p.spawn((Text::new("SPAWN AT      Q  <   >  E"), lib.title(16.0), TextColor(GOLD), sh));
        p.spawn(Node { column_gap: px(6), ..default() }).with_children(|p| {
            for k in [LUGAR as u8].into_iter().chain(0..LUGAR as u8) {
                p.spawn((SaanTxt(k), Node { display: Display::None, min_width: px(64), justify_content: JustifyContent::Center, padding: UiRect::axes(px(8), px(7)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK), BorderColor::all(Color::NONE))).with_children(|p| {
                    p.spawn((Text::new(if k as usize == LUGAR { "Front line".into() } else { format!("{}  {}", TITIK[k as usize], SUNOD[k as usize]) }), lib.text(14.0), TextColor(PAPER)));
                });
            }
        });
    });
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
    session: Option<Res<Session>>, set: Res<Settings>, big: Res<crate::view::BigMap>, mut q: Query<(&L, &mut Text, &mut TextColor)>,
    mut vis: ParamSet<(Query<&mut Visibility, With<Tabla>>, Query<&mut Visibility, With<Klases>>)>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor, &ChildOf)>, mut frames: Query<(&mut BorderColor, &mut Node), (Without<Bar>, Without<KlaseTxt>, Without<SaanTxt>)>, mut cards: Query<(&KlaseTxt, &mut BorderColor)>,
) {
    let Some(s) = session else { return };
    let l = s.laban;
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    let live = !l.laro.royale() && s.phase != Phase::Lobby;
    // huwag takpan ang malaking mapa
    for mut v in &mut vis.p0() { v.set_if_neq(on(live && !big.0)); }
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
            // sumasalakay: natitirang buhay; nagtatanggol: natitirang lugar
            L::Us | L::Them if l.laro == Laro::Salakay => (if (*t == L::Us) == atake(&s) { l.salakay.tiket } else { LUGAR as u16 - l.salakay.kuha.count_ones() as u16 }.to_string(), PAPER),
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
                Laro::Salakay => if atake(&s) { format!("ATTACK   {} lives left   {} places to go", l.salakay.tiket, LUGAR as u32 - l.salakay.kuha.count_ones()) } else { format!("DEFEND   {} places left   enemy has {} lives", LUGAR as u32 - l.salakay.kuha.count_ones(), l.salakay.tiket) },
                Laro::Ffa => format!("First to {} kills", l.laro.goal()),
                Laro::Tdm => format!("First to {} kills", l.laro.goal()),
                _ => format!("First to {}   Hold A, B and C", l.laro.goal()),
            }, PAPER.with_alpha(0.85)),
            L::Point(k) if l.laro == Laro::Salakay => (sektor(&s, *k as usize).map_or(String::new(), |n| TITIK[n].into()), PAPER),
            L::Point(k) => (["A", "B", "C"][*k as usize].into(), PAPER),
        };
        if text.0 != v { text.0 = v; }
        if c.0 != col { c.0 = col; }
    }
    for (b, mut n, mut bg, up) in &mut bars {
        let n_ = sektor(&s, b.0 as usize);
        let p = n_.map_or(l.points[b.0 as usize], |n| l.salakay.puntos[n]);
        n.height = percent(p.k as f32);
        bg.0 = kulay(&s, p.by).with_alpha(0.55);
        if let Ok((mut c, mut n)) = frames.get_mut(up.0) {
            c.set_if_neq(BorderColor::all(if p.owner.is_some() { kulay(&s, p.owner) } else { DIM }));
            let d = if l.laro == Laro::Abc || n_.is_some() { Display::Flex } else { Display::None };
            if n.display != d { n.display = d; }
        }
    }
}

/// Mga marka ng layunin sa mundo; nakadikit sa gilid ng screen kapag wala sa harap.
#[allow(clippy::type_complexity)]
pub fn marka(
    session: Option<Res<Session>>, big: Res<crate::view::BigMap>, win: Query<&Window>, scale: Res<UiScale>, cam: Query<(&Camera, &GlobalTransform), With<MainCam>>, mut q: Query<(&Marka, &mut Node, &mut Visibility, &Children)>,
    mut tips: Query<(&mut BorderColor, &Dulo)>, mut texts: Query<&mut Text, Without<Titik>>, mut letters: Query<(&Titik, &mut Text)>,
) {
    let (Some(s), Ok((c, ct)), Ok(w)) = (session, cam.single(), win.single()) else { return };
    let l = s.laban;
    let a = arena(&s);
    if l.laro.royale() || s.phase != Phase::Playing || big.0 {
        for (_, _, mut v, _) in &mut q { v.set_if_neq(Visibility::Hidden); }
        return;
    }
    for (k, mut t) in &mut letters {
        let x = sektor(&s, k.0 as usize).map_or(["A", "B", "C", "!"][k.0 as usize], |n| TITIK[n]);
        if t.0 != x { t.0 = x.into(); }
    }
    let eye = ct.translation();
    let (sw, sh) = (w.width() / scale.0, w.height() / scale.0);
    for (m, mut n, mut v, kids) in &mut q {
        let k = m.0 as usize;
        let salakay = sektor(&s, k).filter(|n| l.salakay.bukas(*n));
        let at = match (l.laro, a) {
            (Laro::Salakay, _) => salakay.map(|n| (s.world.bandila[n] + Vec3::Y * 9.5, kulay(&s, l.salakay.puntos[n].owner))),
            (Laro::Abc, Some(a)) if k < 3 => Some((a.points[k] + Vec3::Y * 2.6, kulay(&s, l.points[k].owner))),
            (Laro::Bomba, Some(a)) if k < 2 && l.bomb.site.is_none() => Some((a.sites[k] + Vec3::Y * 2.2, if atake(&s) { GOLD } else { BLUE })),
            // ang bomba: laging alam ng umaatake; ng nagtatanggol kapag nakatanim na
            (Laro::Bomba, _) if k == 3 && (l.bomb.site.is_some() && l.bomb.boom > 0 || atake(&s) && l.bomb.carrier != s.id) => {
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
                let x = salakay.filter(|n| l.salakay.kandado[*n] > 0).map_or(format!("{:.0} m", at.distance(eye)), |n| format!("{:.0} m  {}", at.distance(eye), clock((l.salakay.kandado[n] as f32 - s.now()) * DT)));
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
    if !s.royale() && s.me.is_none() && !typing.chat && !typing.paused {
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
                    for k in 0..LUGAR {
                        let (n, p) = (l.salakay, o.salakay);
                        if o.end == 0 { continue }
                        let name = SUNOD[k].to_uppercase();
                        let us = atake(&s);
                        if n.nakuha(k) && !p.nakuha(k) {
                            sfx.play(if us { "win" } else { "lose" }, 0.45, None);
                            h.sabihin(4.0, format!("{name} {}", if us { "SECURED" } else { "HAS FALLEN" }), if us { "You can spawn there now. Supplies are on the way".into() } else { "It is gone for good".into() });
                        } else if n.puntos[k].owner != p.puntos[k].owner && p.puntos[k].owner.is_some() && let Some(t) = n.puntos[k].owner {
                            let mine = t == s.squad();
                            sfx.play(if mine { "pick" } else { "alarm" }, if mine { 0.8 } else { 0.3 }, None);
                            let (a, b) = match (t == l.attack, mine) { (true, true) => ("CAPTURED", "Hold it for 2 minutes"), (true, false) => ("LOST", "Win it back within 2 minutes"), (false, true) => ("RECAPTURED", "Your team holds it again"), _ => ("LOST", "The defenders took it back") };
                            h.sabihin(3.4, format!("{name} {a}"), b.into());
                        }
                    }
                    if l.laro == Laro::Salakay && l.salakay.sektor > o.salakay.sektor && l.salakay.sektor < SEKTOR as u8 {
                        sfx.play("start", 0.6, None);
                        h.sabihin(6.0, format!("SECTOR {}", l.salakay.sektor + 1), if atake(&s) { format!("Move up to {}", bukas_ng(l)) } else { format!("Fall back to {}", bukas_ng(l)) });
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

/// Pagpili ng lugar ng pagbalik habang patay: Q at E.
#[allow(clippy::type_complexity)]
pub fn saan(session: Option<ResMut<Session>>, keys: Res<ButtonInput<KeyCode>>, typing: Res<crate::Typing>, mut root: Query<&mut Visibility, With<Saan>>, mut q: Query<(&SaanTxt, &mut Node, &mut BorderColor)>, mut sfx: Sfx) {
    let Some(mut s) = session else { return };
    let show = s.laban.laro == Laro::Salakay && s.phase == Phase::Playing && s.me.is_none() && s.id.is_some();
    for mut v in &mut root { v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden }); }
    if s.laban.laro != Laro::Salakay { return }
    let (w, a) = (s.laban.salakay, atake(&s));
    let mut pick = s.saan;
    // nawala na ang pinili: bumalik sa kusa
    if pick != KAHIT_SAAN && !w.puwede(pick as usize, a) { pick = KAHIT_SAAN }
    if show && !typing.chat && !typing.paused {
        let list: Vec<u8> = [KAHIT_SAAN].into_iter().chain((0..LUGAR as u8).filter(|k| w.puwede(*k as usize, a))).collect();
        let d = keys.just_pressed(KeyCode::KeyE) as i32 - keys.just_pressed(KeyCode::KeyQ) as i32;
        if d != 0 {
            let i = list.iter().position(|k| *k == pick).unwrap_or(0) as i32;
            pick = list[(i + d).rem_euclid(list.len() as i32) as usize];
            sfx.play("ui", 0.7, None);
        }
    }
    if pick != s.saan {
        s.saan = pick;
        s.send(ClientMsg::Saan(pick));
    }
    for (k, mut n, mut b) in &mut q {
        let auto = k.0 as usize == LUGAR;
        let d = if auto || w.puwede(k.0 as usize, a) { Display::Flex } else { Display::None };
        if n.display != d { n.display = d; }
        b.set_if_neq(BorderColor::all(if auto && pick == KAHIT_SAAN || k.0 == pick { GOLD } else { Color::NONE }));
    }
}

/// Mga bandila at hangganan ng bawat lugar sa Invasion.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn bandila(
    mut commands: Commands, session: Option<Res<Session>>, isla: Res<Isla>, time: Res<Time>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>,
    mut all: Query<&mut Visibility, With<Bandila>>, mut cloth: Query<(&Tela, &mut Transform, &MeshMaterial3d<StandardMaterial>)>, mut rings: Query<(&Gilid, &mut Visibility, &MeshMaterial3d<StandardMaterial>), Without<Bandila>>,
) {
    let live = session.as_ref().filter(|s| s.laban.laro == Laro::Salakay && s.phase != Phase::Lobby);
    let w = &isla.0;
    if all.is_empty() {
        if live.is_none() { return }
        let pole = meshes.add(Cylinder::new(0.055, 9.0));
        let base = meshes.add(Cylinder::new(0.45, 0.35));
        let steel = mats.add(StandardMaterial { base_color: Color::srgb(0.62, 0.63, 0.64), metallic: 0.7, perceptual_roughness: 0.4, ..default() });
        let stone = mats.add(StandardMaterial { base_color: Color::srgb(0.55, 0.53, 0.50), perceptual_roughness: 0.95, ..default() });
        for k in 0..LUGAR {
            let at = w.bandila[k];
            commands.spawn((Bandila, Transform::from_translation(at), Visibility::Hidden)).with_children(|p| {
                p.spawn((Mesh3d(pole.clone()), MeshMaterial3d(steel.clone()), Transform::from_xyz(0.0, 4.5, 0.0)));
                p.spawn((Mesh3d(base.clone()), MeshMaterial3d(stone.clone()), Transform::from_xyz(0.0, 0.12, 0.0)));
                // telang may alon; gumagalaw sa hangin
                let m = mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.9, cull_mode: None, double_sided: true, ..default() });
                p.spawn((Tela(k as u8), Mesh3d(meshes.add(tela())), MeshMaterial3d(m), Transform::from_xyz(0.0, 8.1, 0.0)));
            });
            let m = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
            commands.spawn((Gilid(k as u8), Mesh3d(meshes.add(gilid(w, at))), MeshMaterial3d(m), NotShadowCaster, NotShadowReceiver, Transform::from_translation(at), Visibility::Hidden));
        }
        return;
    }
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut all { v.set_if_neq(on(live.is_some())); }
    let mut paint = |m: &Handle<StandardMaterial>, c: Color| {
        if mats.get(m).is_some_and(|x| x.base_color != c) && let Some(mut x) = mats.get_mut(m) { x.base_color = c; }
    };
    for (k, mut v, m) in &mut rings {
        let s = live.filter(|s| s.phase == Phase::Playing && s.laban.salakay.bukas(k.0 as usize));
        v.set_if_neq(on(s.is_some()));
        if let Some(s) = s { paint(&m.0, kulay(s, s.laban.salakay.puntos[k.0 as usize].owner).with_alpha(0.7)); }
    }
    let Some(s) = live else { return };
    for (k, mut t, m) in &mut cloth {
        let q = s.laban.salakay.puntos[k.0 as usize];
        paint(&m.0, kulay(s, q.owner));
        // bumababa ang bandila habang inaagaw
        t.translation.y = 8.1 - 5.2 * q.k as f32 / 100.0;
        let n = time.elapsed_secs() + k.0 as f32;
        t.rotation = Quat::from_rotation_y(0.9 + 0.16 * (n * 1.3).sin() + 0.06 * (n * 4.1).sin()) * Quat::from_rotation_x(0.07 * (n * 2.3).sin());
    }
}
/// Parihabang tela na may alon, nakakabit ang kaliwang gilid sa poste.
fn tela() -> Mesh {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let (w, h, n) = (2.5f32, 1.5f32, 14u32);
    let (mut p, mut nr, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (a, k) = (t * 7.5, 0.17 * t.sqrt());
        let d = Vec3::new(-7.5 / w * k * a.cos(), 0.0, 1.0).normalize();
        for (v, y) in [(0.0, h * 0.5), (1.0, -h * 0.5)] {
            p.push([0.06 + t * w, y - 0.10 * t * t, k * a.sin()]);
            nr.push(d.to_array());
            uv.push([t, v]);
        }
        if i < n { let b = i * 2; ix.extend([b, b + 1, b + 2, b + 2, b + 1, b + 3]); }
    }
    Mesh::new(PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nr).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix))
}
/// Singsing na nakalapat sa lupa.
fn gilid(w: &shared::World, at: Vec3) -> Mesh {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let n = 160u32;
    let (mut p, mut ix) = (vec![], vec![]);
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        for r in [SAKOP_R - 0.35, SAKOP_R] {
            let (x, z) = (at.x + r * a.cos(), at.z + r * a.sin());
            p.push([x - at.x, w.height(x, z).max(0.02) + 0.10 - at.y, z - at.z]);
        }
        if i < n { let b = i * 2; ix.extend([b, b + 2, b + 1, b + 1, b + 2, b + 3]); }
    }
    let nr = vec![[0.0, 1.0, 0.0]; p.len()];
    let uv = vec![[0.0, 0.0]; p.len()];
    Mesh::new(PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nr).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix))
}

/// Ang ikaapat na marka sa mapa ay bomba, maliban sa Invasion kung saan ito ang D.
pub fn titik(session: Option<Res<Session>>, mut q: Query<(&crate::hud::PinTxt, &mut Text)>) {
    let x = if session.is_some_and(|s| s.laban.laro == Laro::Salakay) { "D" } else { "!" };
    for (k, mut t) in &mut q {
        if k.0 == 3 && t.0 != x { t.0 = x.into(); }
    }
}
