//! Lahat ng nasa ibabaw ng laro: buhay, bala, mapa, compass, zone, gamit, balita ng laban at resulta.
use crate::assets::Library;
use crate::cars::Hop;
use crate::isla::Isla;
use crate::session::{GameMsg, Session, Wish};
use crate::soldiers::{Soldier, looked_at};
use crate::view::{BigMap, MainCam};
use crate::{Screen, Typing};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::UiTransform;
use shared::net::*;
use shared::*;

pub const GREEN: Color = Color::srgb(0.52, 0.78, 0.42);
pub const GOLD: Color = Color::srgb(0.96, 0.76, 0.30);
pub const BLUE: Color = Color::srgb(0.36, 0.66, 1.0);
pub const INK: Color = Color::srgba(0.04, 0.05, 0.05, 0.66);
pub const PAPER: Color = Color::srgb(0.94, 0.93, 0.88);
pub const DIM: Color = Color::srgb(0.68, 0.69, 0.64);
pub const RED: Color = Color::srgb(0.92, 0.24, 0.18);
/// Kulay ng bawat antas ng vest at helmet.
const LEVEL: [Color; 4] = [DIM, PAPER, GREEN, GOLD];

#[derive(Component)]
pub struct HudRoot;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum T {
    Hp, Ammo, Reserve, Weapon, Alive, Kills, Zone, Center, Sub, Net, Hint, Say, Heals, Vest, Helmet, Pick, PickSub, Air, Act, Watch, Got, Voice, Layo, Mortar, Slot(u8),
}
#[derive(Component)]
pub struct HpBar;
#[derive(Component)]
pub struct ActBar;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Only {
    Alive, Pick, Act, Air, Watch, Slot(u8),
}
#[derive(Component)]
pub struct Cross(usize);
#[derive(Component)]
pub struct Dot;
/// Saan nakatutok ang kanyon ng tanke.
#[derive(Component)]
pub struct Kanyon;
#[derive(Component)]
pub struct ScopeUi;
/// Scope ng tanke: bintana, layo ng tinititigan, at anggulo ng turret sa katawan.
#[derive(Component)]
pub struct TankUi;
#[derive(Component)]
pub struct TankRange;
#[derive(Component)]
pub struct TankHull;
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
pub struct ResultUi;
#[derive(Component)]
pub struct Tag(usize);
#[derive(Component)]
pub struct Tick(i32);
#[derive(Component)]
pub struct MiniImage;
#[derive(Component)]
pub struct BigUi;
/// Mapa sa loob ng BigUi, at mga pangalan ng lugar dito.
#[derive(Component)]
pub struct BigImage;
#[derive(Component)]
pub struct Lugar;
/// Sulat sa tabi ng bilang ng buhay (o ng namatay sa maliliit na mapa).
#[derive(Component)]
pub struct AliveTag;
/// Ilang putok at natumba ang sabay na nakikita sa mapa.
const PINGS: usize = 14;
const FALLEN: usize = 6;
/// Hanggang saan (metro) lumalabas sa mapa ang putok ng baril.
fn loud(w: WeaponId) -> f32 {
    match w {
        WeaponId::P12 | WeaponId::S38 => 170.0,
        WeaponId::Sm9 => 190.0,
        WeaponId::Lr7 | WeaponId::K30 | WeaponId::Dm14 | WeaponId::Rpg | WeaponId::Mortar | WeaponId::Kal50 => 480.0,
        _ => 330.0,
    }
}
#[derive(Component)]
pub struct NearMark(usize);
#[derive(Component)]
pub struct PingTick(usize);

/// Guhit sa scope: kung saan itututok para sa ganitong layo (m).
#[derive(Component)]
pub struct Mil(f32);
#[derive(Component)]
pub struct MortarUi;
#[derive(Component)]
pub struct MortarImage;
/// Laki ng mapa ng mortar, at metro mula gitna hanggang gilid nito.
const TUTOK: f32 = 330.0;
const TUTOK_R: f32 = 150.0;
const CRATES: usize = 6;

/// Aling mapa: maliit, malaki, o ang sa mortar.
#[derive(Clone, Copy, PartialEq)]
enum Map {
    Mini,
    Big,
    Mortar,
}
/// Bagay na iginuguhit sa mapa.
#[derive(Component, Clone, Copy)]
pub struct Pin {
    on: Map,
    what: What,
}
#[derive(Component)]
pub struct PinTxt(pub u8);
#[derive(Clone, Copy, PartialEq)]
pub enum What {
    Me, Mate(u8), Now, Next, Plane, Path, Ping(u8), Down(u8), Crate(u8), Target, Punto(u8),
}

#[derive(Resource, Default)]
pub struct HudState {
    got: Vec<(f32, String)>,
    /// Gaano na katagal nakasakay.
    ride: f32,
    hit: f32,
    hit_kill: bool,
    hurt: [(f32, Vec3); 4],
    /// Mga putok sa paligid: (natitira 0-1, saan, sino, pagsabog).
    shots: Vec<(f32, Vec3, u8, bool)>,
    /// Muntik nang tamaan o malapit ang putok: arko sa gitna ng screen.
    near: [(f32, Vec3); 4],
    /// Saan may natumba: (natitirang segundo, saan, kakampi).
    downs: Vec<(f32, Vec3, bool)>,
    center: (f32, String, String),
    pain: f32,
}

pub fn abs() -> Node {
    Node { position_type: PositionType::Absolute, ..default() }
}
fn label(p: &mut ChildSpawnerCommands, lib: &Library, t: T, size: f32, c: Color, big: bool) {
    p.spawn((t, Text::new(""), if big { lib.title(size) } else { lib.text(size) }, TextColor(c), TextShadow { offset: Vec2::ONE, color: Color::srgba(0.0, 0.0, 0.0, 0.6) }));
}
const MINI: f32 = 204.0;
/// Metro mula gitna hanggang gilid ng maliit na mapa.
const MINI_R: f32 = 170.0;
const MINI_SMALL: f32 = 62.0;

fn pins(p: &mut ChildSpawnerCommands, lib: &Library, on: Map) {
    let ring = |c: Color, w: f32| (Node { border: UiRect::all(px(w)), border_radius: BorderRadius::MAX, ..abs() }, BorderColor::all(c), Visibility::Hidden);
    p.spawn((Pin { on, what: What::Now }, ring(BLUE.with_alpha(0.95), 2.0)));
    p.spawn((Pin { on, what: What::Next }, ring(PAPER, 1.5)));
    p.spawn((Pin { on, what: What::Path }, Node { height: px(2), ..abs() }, BackgroundColor(GOLD.with_alpha(0.8)), UiTransform::IDENTITY, Visibility::Hidden));
    p.spawn((Pin { on, what: What::Plane }, Node { width: px(10), height: px(10), border_radius: BorderRadius::all(px(2)), ..abs() }, BackgroundColor(GOLD), UiTransform::from_rotation(Rot2::radians(0.785)), Visibility::Hidden));
    for k in 0..LUGAR as u8 {
        // A, B, C at ang bomba; A hanggang J sa Invasion
        p.spawn((Pin { on, what: What::Punto(k) }, Node { width: px(18), height: px(18), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(if k == 3 { 9 } else { 3 })), ..abs() }, BackgroundColor(INK), BorderColor::all(PAPER), Visibility::Hidden)).with_children(|p| { p.spawn((PinTxt(k), Text::new(["A", "B", "C", "!", "E", "F", "G", "H", "I", "J"][k as usize]), lib.text(12.0), TextColor(PAPER))); });
    }
    for k in 0..30 {
        p.spawn((Pin { on, what: What::Mate(k) }, Node { width: px(9), height: px(9), border_radius: BorderRadius::all(px(5)), border: UiRect::all(px(1)), ..abs() }, BackgroundColor(GREEN), BorderColor::all(Color::BLACK), Visibility::Hidden));
    }
    for k in 0..CRATES as u8 {
        // supply crate: gintong kahon na may ekis na strap
        p.spawn((Pin { on, what: What::Crate(k) }, Node { width: px(13), height: px(13), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(2)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() }, BackgroundColor(GOLD), BorderColor::all(Color::BLACK), Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { left: px(4), top: px(0), width: px(2), height: px(10), ..abs() }, BackgroundColor(RED)));
            p.spawn((Node { left: px(0), top: px(4), width: px(10), height: px(2), ..abs() }, BackgroundColor(RED)));
        });
    }
    if on == Map::Mortar {
        p.spawn((Pin { on, what: What::Target }, Node { border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() }, BorderColor::all(RED), BackgroundColor(RED.with_alpha(0.22)), Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { width: px(4), height: px(4), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(PAPER)));
        });
    }
    for k in 0..FALLEN as u8 {
        // ekis kung saan may natumba
        p.spawn((Pin { on, what: What::Down(k) }, Node { width: px(0), height: px(0), ..abs() }, Visibility::Hidden)).with_children(|p| {
            for r in [0.785f32, -0.785] {
                p.spawn((Node { left: px(-6), top: px(-1), width: px(12), height: px(2.5), ..abs() }, BackgroundColor(RED), UiTransform::from_rotation(Rot2::radians(r))));
            }
        });
    }
    for k in 0..PINGS as u8 {
        p.spawn((Pin { on, what: What::Ping(k) }, Node { width: px(10), height: px(10), border_radius: BorderRadius::all(px(6)), border: UiRect::all(px(1.5)), ..abs() }, BackgroundColor(RED), BorderColor::all(Color::BLACK), Visibility::Hidden));
    }
    p.spawn((Pin { on, what: What::Me }, Node { width: px(12), height: px(12), ..abs() }, UiTransform::IDENTITY, Visibility::Hidden)).with_children(|p| {
        p.spawn((Node { left: px(1), top: px(1), width: px(10), height: px(10), border_radius: BorderRadius::all(px(5)), border: UiRect::all(px(1)), ..abs() }, BackgroundColor(GOLD), BorderColor::all(Color::BLACK)));
        p.spawn((Node { top: px(-7), left: px(4.5), width: px(3), height: px(9), ..abs() }, BackgroundColor(GOLD)));
    });
}

pub fn spawn(mut commands: Commands, lib: Res<Library>, isla: Res<Isla>) {
    commands.insert_resource(HudState::default());
    commands.spawn((HudRoot, Node { width: percent(100), height: percent(100), ..default() }, GlobalZIndex(1))).with_children(|root| {
        // scope ng mga sniper
        root.spawn((TankUi, Node { width: percent(100), height: percent(100), ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { width: percent(100), height: percent(100), ..abs() }, BackgroundColor(Color::srgba(0.10, 0.30, 0.14, 0.10))));
            // bilugang bintana: makapal na gilid ang nagtatakip sa labas
            p.spawn(Node { left: percent(12), right: percent(12), top: percent(7), bottom: percent(7), ..abs() }).with_children(|p| {
                p.spawn((Node { left: px(-700), right: px(-700), top: px(-700), bottom: px(-700), border: UiRect::all(px(700)), border_radius: BorderRadius::all(px(810)), ..abs() }, BorderColor::all(Color::srgb(0.006, 0.008, 0.007))));
                p.spawn((Node { left: px(-3), right: px(-3), top: px(-3), bottom: px(-3), border: UiRect::all(px(4)), border_radius: BorderRadius::all(px(112)), ..abs() }, BorderColor::all(Color::srgba(0.20, 0.26, 0.20, 0.9))));
            });
            let ink = Color::srgba(0.62, 1.0, 0.62, 0.92);
            let mut bar = |x: f32, y: f32, w: f32, h: f32| { p.spawn((Node { left: percent(50), top: percent(50), margin: UiRect { left: px(x), top: px(y), ..default() }, width: px(w), height: px(h), ..abs() }, BackgroundColor(ink), Outline { width: px(1), offset: px(0), color: Color::srgba(0.0, 0.0, 0.0, 0.45) })); };
            // krus na may puwang, at mga guhit sa gilid
            for (x, y, w, h) in [(-150.0, -1.0, 120.0, 2.0), (30.0, -1.0, 120.0, 2.0), (-1.0, 30.0, 2.0, 120.0), (-1.0, -54.0, 2.0, 24.0), (-1.0, -1.0, 2.0, 2.0)] { bar(x, y, w, h); }
            for k in 1..4 {
                let d = 30.0 + k as f32 * 30.0;
                for x in [-d, d] { bar(x - 1.0, -6.0, 2.0, 12.0); }
                bar(-8.0, d, 16.0, 2.0);
            }
            // sulok ng tutukan
            for (x, y) in [(-22.0f32, -22.0f32), (22.0, -22.0), (-22.0, 22.0), (22.0, 22.0)] {
                bar(if x < 0.0 { x } else { x - 9.0 }, y - if y > 0.0 { 2.0 } else { 0.0 }, 9.0, 2.0);
                bar(x - if x > 0.0 { 2.0 } else { 0.0 }, if y < 0.0 { y } else { y - 9.0 }, 2.0, 9.0);
            }
            p.spawn((TankRange, Text::new(""), lib.text(19.0), TextColor(ink), TextShadow { offset: Vec2::ONE, color: Color::BLACK }, Node { left: percent(50), top: percent(50), margin: UiRect { left: px(40), top: px(36), ..default() }, ..abs() }));
            p.spawn((Text::new(format!("{:.1}x", 1.0 / crate::view::SILIP)), lib.text(19.0), TextColor(ink), TextShadow { offset: Vec2::ONE, color: Color::BLACK }, Node { right: percent(17), top: percent(13), ..abs() }));
            // katawan ng tanke mula sa itaas; pataas = saan nakatingin
            p.spawn(Node { left: percent(17), bottom: percent(15), width: px(64), height: px(64), ..abs() }).with_children(|p| {
                p.spawn((TankHull, Node { left: px(18), top: px(8), width: px(28), height: px(48), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(4)), ..abs() }, BorderColor::all(ink), UiTransform::IDENTITY)).with_children(|p| {
                    p.spawn((Node { left: px(5), top: px(3), width: px(14), height: px(3), ..abs() }, BackgroundColor(ink)));
                });
                p.spawn((Node { left: px(31), top: px(-4), width: px(2), height: px(36), ..abs() }, BackgroundColor(ink)));
                p.spawn((Node { left: px(25), top: px(25), width: px(14), height: px(14), border_radius: BorderRadius::MAX, ..abs() }, BackgroundColor(ink)));
            });
        });
        root.spawn((ScopeUi, Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, ..abs() }, Visibility::Hidden)).with_children(|p| {
            let black = BackgroundColor(Color::BLACK);
            p.spawn((Node { flex_grow: 1.0, height: percent(100), ..default() }, black));
            p.spawn(Node { height: percent(100), aspect_ratio: Some(1.0), overflow: Overflow::clip(), ..default() }).with_children(|p| {
                p.spawn((Node { left: percent(-30), top: percent(-30), width: percent(160), height: percent(160), border: UiRect::all(percent(31)), border_radius: BorderRadius::all(percent(50)), ..abs() }, BorderColor::all(Color::BLACK)));
                p.spawn((Node { left: percent(50), top: px(0), width: px(1.5), height: percent(100), ..abs() }, black));
                p.spawn((Node { top: percent(50), left: px(0), height: px(1.5), width: percent(100), ..abs() }, black));
                // bawat guhit ay layo: doon ilagay ang ulo ng kalaban na ganoon kalayo
                for (k, d) in [200.0f32, 300.0, 400.0, 500.0].into_iter().enumerate() {
                    p.spawn((Mil(d), Node { top: percent(50), left: percent(48.5), height: px(1.5), width: percent(3), ..abs() }, black)).with_children(|p| {
                        let side = if k % 2 == 0 { Node { left: percent(112), top: px(-7), ..abs() } } else { Node { right: percent(112), top: px(-7), ..abs() } };
                        p.spawn((side, Text::new(format!("{d:.0}")), lib.text(11.0), TextColor(Color::BLACK)));
                    });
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
        root.spawn((Kanyon, Node { width: px(34), height: px(34), margin: UiRect { left: px(-17), top: px(-17), ..default() }, border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() }, BorderColor::all(PAPER.with_alpha(0.9)), Visibility::Hidden)).with_child((Node { width: px(4), height: px(4), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(PAPER)));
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
        // saan galing ang mga putok sa malapit
        for k in 0..4 {
            root.spawn((NearMark(k), Node { left: percent(50), top: percent(50), width: px(0), height: px(0), ..abs() }, UiTransform::IDENTITY, Visibility::Hidden)).with_children(|p| {
                p.spawn((Node { left: px(-26), top: px(-196), width: px(52), height: px(4), border_radius: BorderRadius::all(px(3)), ..abs() }, BackgroundColor(GOLD)));
                p.spawn((Node { left: px(-5), top: px(-206), width: px(10), height: px(10), ..abs() }, BackgroundColor(GOLD), UiTransform::from_rotation(Rot2::radians(0.785))));
            });
        }
        // layo ng tinututukan
        root.spawn((Node { left: percent(52.2), top: percent(46.2), ..abs() },)).with_children(|p| label(p, &lib, T::Layo, 14.0, PAPER, false));
        // mapa ng mortar: gitna = babagsakan
        root.spawn((MortarUi, Node { left: percent(53), top: percent(11), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6), ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { width: px(TUTOK), height: px(TUTOK), overflow: Overflow::clip(), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(4)), ..default() }, BorderColor::all(PAPER.with_alpha(0.55)), BackgroundColor(Color::srgb(0.06, 0.16, 0.22)))).with_children(|p| {
                p.spawn((MortarImage, Node { width: px(MAP / TUTOK_R * TUTOK / 2.0), height: px(MAP / TUTOK_R * TUTOK / 2.0), ..abs() }, ImageNode::new(lib.map.clone())));
                pins(p, &lib, Map::Mortar);
            });
            p.spawn((Node { padding: UiRect::axes(px(12), px(5)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| label(p, &lib, T::Mortar, 15.0, PAPER, false));
        });
        // pangalan ng kakampi
        for k in 0..MAX_PLAYERS {
            root.spawn((Tag(k), Text::new(""), lib.text(13.0), TextColor(GREEN), TextShadow { offset: Vec2::ONE, color: Color::BLACK }, abs(), Visibility::Hidden));
        }
        // maliit na mapa
        root.spawn((Node { left: px(18), top: px(18), width: px(MINI), height: px(MINI), overflow: Overflow::clip(), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(4)), ..abs() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.25)), BackgroundColor(Color::srgb(0.14, 0.36, 0.49)))).with_children(|p| {
            p.spawn((MiniImage, Node { width: px(MAP / MINI_R * MINI / 2.0), height: px(MAP / MINI_R * MINI / 2.0), ..abs() }, ImageNode::new(lib.map.clone())));
            pins(p, &lib, Map::Mini);
        });
        root.spawn(Node { left: px(18), top: px(MINI + 26.0), flex_direction: FlexDirection::Column, row_gap: px(3), ..abs() }).with_children(|p| {
            label(p, &lib, T::Zone, 15.0, PAPER, false);
            label(p, &lib, T::Net, 12.0, DIM, false);
            label(p, &lib, T::Voice, 14.0, GREEN, false);
        });
        // compass
        root.spawn(Node { width: percent(100), top: px(12), justify_content: JustifyContent::Center, ..abs() }).with_children(|p| {
            p.spawn(Node { width: px(420), height: px(34), overflow: Overflow::clip(), ..default() }).with_children(|p| {
                for k in 0..24 {
                    let deg = k * 15;
                    let (t, big) = match deg {
                        0 => ("N".to_string(), true),
                        90 => ("E".to_string(), true),
                        180 => ("S".to_string(), true),
                        270 => ("W".to_string(), true),
                        _ => (deg.to_string(), false),
                    };
                    p.spawn((Tick(deg), Node { width: px(40), justify_content: JustifyContent::Center, top: px(if big { 0 } else { 6 }), ..abs() })).with_children(|p| {
                        p.spawn((Text::new(t), if big { lib.title(22.0) } else { lib.text(13.0) }, TextColor(if big { PAPER } else { PAPER.with_alpha(0.7) }), TextShadow { offset: Vec2::ONE, color: Color::BLACK }));
                    });
                }
                for k in 0..PINGS {
                    p.spawn((PingTick(k), Node { width: px(5), height: px(12), top: px(21), border_radius: BorderRadius::all(px(2)), ..abs() }, BackgroundColor(RED), Visibility::Hidden));
                }
                p.spawn((Tick(-1), Node { width: px(8), height: px(8), top: px(24), border_radius: BorderRadius::all(px(4)), ..abs() }, BackgroundColor(BLUE)));
                p.spawn((Node { left: px(209), top: px(27), width: px(2), height: px(7), ..abs() }, BackgroundColor(GOLD)));
            });
        });
        // buhay pa at kills
        root.spawn(Node { right: px(18), top: px(16), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(8), ..abs() }).with_children(|p| {
            p.spawn(Node { column_gap: px(6), ..default() }).with_children(|p| {
                for (t, n) in [(T::Alive, "ALIVE"), (T::Kills, "KILLS")] {
                    p.spawn((Node { align_items: AlignItems::Center, column_gap: px(8), padding: UiRect::axes(px(11), px(3)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                        label(p, &lib, t, 24.0, PAPER, true);
                        let mut e = p.spawn((Text::new(n), lib.text(12.0), TextColor(DIM)));
                        if t == T::Alive { e.insert(AliveTag); }
                    });
                }
            });
            p.spawn((Feed, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(4), ..default() }));
        });
        // buhay, vest at helmet
        root.spawn((Only::Alive, Node { width: percent(100), bottom: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(5), ..abs() })).with_children(|p| {
            p.spawn(Node { width: px(390), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::End, ..default() }).with_children(|p| {
                p.spawn(Node { column_gap: px(14), ..default() }).with_children(|p| {
                    label(p, &lib, T::Vest, 14.0, DIM, false);
                    label(p, &lib, T::Helmet, 14.0, DIM, false);
                });
                label(p, &lib, T::Heals, 14.0, PAPER, false);
            });
            p.spawn((Node { width: px(390), height: px(24), border_radius: BorderRadius::all(px(3)), overflow: Overflow::clip(), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((HpBar, Node { width: percent(100), height: percent(100), ..abs() }, BackgroundColor(PAPER)));
                p.spawn(Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() }).with_children(|p| { p.spawn((T::Hp, Text::new(""), lib.title(16.0), TextColor(Color::srgb(0.08, 0.09, 0.08)))); });
            });
        });
        // baril at bala
        root.spawn((Only::Alive, Node { right: px(18), bottom: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(5), ..abs() })).with_children(|p| {
            for k in 0..5u8 {
                p.spawn((Only::Slot(k), Node { width: px(188), justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(px(10), px(3)), border: UiRect::right(px(3)), border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(INK), BorderColor::all(Color::NONE))).with_children(|p| {
                    p.spawn((Text::new((k + 1).to_string()), lib.text(13.0), TextColor(DIM)));
                    label(p, &lib, T::Slot(k), 15.0, PAPER, false);
                });
            }
            p.spawn((Node { width: px(188), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::End, padding: UiRect::axes(px(10), px(3)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn(Node { padding: UiRect::bottom(px(7)), ..default() }).with_children(|p| label(p, &lib, T::Weapon, 14.0, DIM, false));
                p.spawn(Node { align_items: AlignItems::End, column_gap: px(7), ..default() }).with_children(|p| {
                    label(p, &lib, T::Ammo, 40.0, PAPER, true);
                    p.spawn(Node { padding: UiRect::bottom(px(5)), ..default() }).with_children(|p| label(p, &lib, T::Reserve, 20.0, DIM, true));
                });
            });
        });
        // pagpulot
        root.spawn((Only::Pick, Node { left: percent(56), top: percent(53), align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(9), px(6)), border_radius: BorderRadius::all(px(3)), ..abs() }, BackgroundColor(INK), Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { padding: UiRect::axes(px(8), px(2)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(PAPER))).with_children(|p| { p.spawn((Text::new("F"), lib.title(17.0), TextColor(Color::BLACK))); });
            p.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|p| {
                label(p, &lib, T::Pick, 17.0, PAPER, false);
                label(p, &lib, T::PickSub, 13.0, DIM, false);
            });
        });
        // ginagawa: reload o gamot
        root.spawn((Only::Act, Node { width: percent(100), top: percent(60), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(5), ..abs() }, Visibility::Hidden)).with_children(|p| {
            label(p, &lib, T::Act, 15.0, PAPER, false);
            p.spawn((Node { width: px(170), height: px(5), border_radius: BorderRadius::all(px(3)), overflow: Overflow::clip(), ..default() }, BackgroundColor(INK))).with_children(|p| { p.spawn((ActBar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(GOLD))); });
        });
        // taas habang bumabagsak
        root.spawn((Only::Air, Node { width: percent(100), top: percent(74), justify_content: JustifyContent::Center, ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { padding: UiRect::axes(px(16), px(6)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| label(p, &lib, T::Air, 17.0, PAPER, false));
        });
        root.spawn((Only::Alive, Node { left: percent(56), top: percent(62), ..abs() })).with_children(|p| label(p, &lib, T::Got, 14.0, PAPER, false));
        root.spawn((Only::Watch, Node { width: percent(100), bottom: px(34), justify_content: JustifyContent::Center, ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { padding: UiRect::axes(px(16), px(6)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK))).with_children(|p| label(p, &lib, T::Watch, 17.0, PAPER, false));
        });
        root.spawn(Node { left: px(20), bottom: px(20), flex_direction: FlexDirection::Column, row_gap: px(3), max_width: px(430), ..abs() }).with_children(|p| {
            p.spawn((ChatLog, Node { flex_direction: FlexDirection::Column, row_gap: px(3), ..default() }));
            label(p, &lib, T::Say, 16.0, PAPER, false);
            label(p, &lib, T::Hint, 12.0, DIM, false);
        });
        root.spawn(Node { width: percent(100), top: percent(24), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..abs() }).with_children(|p| {
            p.spawn((T::Center, Text::new(""), lib.title(32.0), TextColor(PAPER), TextShadow { offset: Vec2::splat(2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.7) }));
            p.spawn((T::Sub, Text::new(""), lib.text(17.0), TextColor(PAPER), TextShadow { offset: Vec2::ONE, color: Color::BLACK }));
        });
        // malaking mapa
        root.spawn((BigUi, Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), Visibility::Hidden)).with_children(|p| {
            p.spawn((BigImage, Node { height: percent(92), aspect_ratio: Some(1.0), overflow: Overflow::clip(), border: UiRect::all(px(2)), ..default() }, BorderColor::all(PAPER.with_alpha(0.5)), ImageNode::new(lib.map.clone()))).with_children(|p| {
                for (n, at) in &isla.0.pois {
                    p.spawn((Lugar, Node { left: percent((at.x / MAP + 0.5) * 100.0 - 10.0), top: percent((at.z / MAP + 0.5) * 100.0 - 6.6), width: percent(20), justify_content: JustifyContent::Center, ..abs() },)).with_children(|p| {
                        p.spawn((Text::new(n.to_uppercase()), lib.title(16.0), TextColor(PAPER), TextShadow { offset: Vec2::ONE, color: Color::BLACK }));
                    });
                }
                pins(p, &lib, Map::Big);
            });
        });
        crate::laro::spawn(root, &lib);
        root.spawn((ResultUi, Node { width: percent(100), top: percent(17), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6), ..abs() }, Visibility::Hidden));
        root.spawn((Board, Node { width: percent(100), top: px(172), justify_content: JustifyContent::Center, column_gap: px(12), ..abs() }, Visibility::Hidden));
    });
}

impl HudState {
    /// Malaking balita sa gitna.
    pub fn sabihin(&mut self, secs: f32, big: String, small: String) {
        self.center = (secs, big, small);
    }
    /// Ituro sa paligid ng crosshair kung saan galing.
    fn close(&mut self, at: Vec3, k: f32) {
        let i = (0..4).find(|i| self.near[*i].0 > 0.0 && self.near[*i].1.distance(at) < 4.0).unwrap_or_else(|| (0..4).min_by(|a, b| self.near[*a].0.total_cmp(&self.near[*b].0)).unwrap());
        self.near[i] = (self.near[i].0.max(k), at);
    }
}
/// Dumaan nang malapit ang bala.
pub fn whizzes(mut m: MessageReader<crate::lipad::Whiz>, mut h: ResMut<HudState>) {
    for w in m.read() {
        h.close(w.from, 1.0);
    }
}
/// Mga guhit ng layo sa scope: galing sa mismong lipad ng bala ng hawak na baril.
pub fn mils(session: Option<Res<Session>>, cam: Query<&Projection, With<MainCam>>, mut q: Query<(&Mil, &mut Node, &mut Visibility)>, tutok: Res<crate::lipad::Tutok>, mut ui: Query<&mut Visibility, (With<MortarUi>, Without<Mil>)>, mut img: Query<&mut Node, (With<MortarImage>, Without<Mil>)>) {
    if let Ok(mut v) = ui.single_mut() {
        v.set_if_neq(if tutok.0.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let (Some((at, ..)), Ok(mut n)) = (tutok.0, img.single_mut()) {
        let k = TUTOK / 2.0 / TUTOK_R;
        (n.left, n.top) = (px(TUTOK / 2.0 - (at.x + MAP / 2.0) * k), px(TUTOK / 2.0 - (at.z + MAP / 2.0) * k));
    }
    let Some(w) = session.and_then(|s| s.me).filter(|m| m.weapon().stats().scope && m.aim > 0.5).map(|m| m.weapon()) else { return };
    let fov = cam.single().ok().and_then(|p| if let Projection::Perspective(p) = p { Some(p.fov) } else { None }).unwrap_or(0.9);
    let mut last = 50.0;
    for (m, mut n, mut v) in &mut q {
        let y = 50.0 + (w.hold(m.0) - w.zeroed()).tan() / (fov / 2.0).tan() * 50.0;
        // huwag magpatong-patong, at huwag lumampas sa salamin
        let ok = y - last > 0.9 && y < 88.0;
        if ok { last = y }
        n.top = percent(y);
        v.set_if_neq(if ok { Visibility::Inherited } else { Visibility::Hidden });
    }
}

pub fn events(mut commands: Commands, mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, lib: Res<Library>, mut h: ResMut<HudState>, feed: Query<Entity, With<Feed>>, log: Query<Entity, With<ChatLog>>, mut sfx: crate::fx::Sfx, mut was: Local<Option<Phase>>) {
    let Some(s) = session else {
        msgs.clear();
        *was = None;
        return;
    };
    for m in msgs.read() {
        let GameMsg::Net(m) = m else {
            if let GameMsg::Sim(SimEvent::Exit) = m {
                h.center = (0.0, String::new(), String::new());
            }
            continue;
        };
        match m {
            ServerMsg::Kill { killer, victim, cause, head, .. } | ServerMsg::Down { by: killer, victim, cause, head, .. } => {
                let down = matches!(m, ServerMsg::Down { .. });
                if let ServerMsg::Kill { at, .. } = m {
                    // marka sa mapa kung saan may natumba
                    h.downs.push((9.0, *at, s.mate(*victim) || Some(*victim) == s.id));
                    if h.downs.len() > FALLEN {
                        h.downs.remove(0);
                    }
                }
                let col = |id: u8| if Some(id) == s.id { GOLD } else if s.mate(id) { GREEN } else { PAPER };
                let how = match cause {
                    Cause::Gun(w) => w.stats().name.to_string(),
                    Cause::Zone => "ZONE".into(),
                    Cause::Fall => "FALL".into(),
                    Cause::Guho => "CRUSHED".into(),
                    Cause::Bomba => "BOMB".into(),
                    Cause::Car(k) => k.stats().name.into(),
                };
                if let Ok(f) = feed.single() {
                    let mine = *killer == s.id || Some(*victim) == s.id;
                    commands.entity(f).with_children(|p| {
                        p.spawn((Expire(6.0), Node { column_gap: px(9), padding: UiRect::axes(px(9), px(3)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(INK), BorderColor::all(if mine { GOLD } else { Color::NONE }))).with_children(|p| {
                            if let Some(k) = killer.filter(|k| k != victim) {
                                p.spawn((Text::new(s.name(k)), lib.text(14.0), TextColor(col(k))));
                            }
                            p.spawn((Text::new(how.clone()), lib.text(14.0), TextColor(DIM)));
                            if *head {
                                p.spawn((Text::new("HEADSHOT"), lib.text(14.0), TextColor(RED)));
                            }
                            p.spawn((Text::new(s.name(*victim)), lib.text(14.0), TextColor(col(*victim))));
                            if down {
                                p.spawn((Text::new("DOWNED"), lib.text(14.0), TextColor(RED)));
                            }
                        });
                    });
                }
                if Some(*victim) == s.id {
                    let by = killer.filter(|k| Some(*k) != s.id).map_or(if *cause == Cause::Zone { if s.royale() { "The zone caught you" } else { "You left the battlefield" }.to_string() } else { how.clone() }, |k| format!("{}   {how}", s.name(k)));
                    h.center = if down { (4.5, "YOU ARE DOWN".into(), format!("{by}\nCrawl to safety and wait for a teammate")) } else { (4.0, "YOU DIED".into(), by) };
                } else if *killer == s.id {
                    h.center = (2.2, if down { "KNOCKED DOWN".into() } else if *head { "HEADSHOT".into() } else { "ELIMINATED".into() }, format!("{}   {how}", s.name(*victim)));
                } else if down && s.mate(*victim) && s.me.is_some_and(|m| !m.down) {
                    sfx.play("alarm", 0.22, None);
                    h.center = (3.5, format!("{} IS DOWN", s.name(*victim).to_uppercase()), "Get close and hold F to revive".into());
                }
            }
            ServerMsg::Up { id, by } => {
                if Some(*id) == s.id {
                    sfx.play("heal", 0.7, None);
                    h.center = (2.6, "YOU ARE BACK UP".into(), format!("Revived by {}", s.name(*by)));
                } else if Some(*by) == s.id {
                    sfx.play("heal", 0.7, None);
                    h.center = (2.2, format!("YOU REVIVED {}", s.name(*id).to_uppercase()), String::new());
                }
            }
            ServerMsg::Got { item, n } => {
                sfx.play("pick", 0.45, None);
                h.got.insert(0, (2.6, if matches!(item, Item::Ammo(_)) { format!("+{n}  {}", item.name()) } else { format!("+  {}", item.name()) }));
                h.got.truncate(4);
            }
            // putok ng kalaban: ipakita agad sa mapa, compass at paligid ng crosshair kahit hindi ka tinatamaan
            ServerMsg::Shot { id, weapon, origin, .. } if !weapon.melee() && Some(*id) != s.id && !s.mate(*id) => {
                let me = s.me.map_or(*origin, |m| m.pos + Vec3::Y * 1.2);
                let d = me.distance(*origin);
                if d < loud(*weapon) {
                    match h.shots.iter_mut().find(|x| x.2 == *id && !x.3) {
                        Some(x) => (x.0, x.1) = (1.0, *origin),
                        None => {
                            if h.shots.len() >= PINGS {
                                let k = (0..h.shots.len()).min_by(|a, b| h.shots[*a].0.total_cmp(&h.shots[*b].0)).unwrap();
                                h.shots.swap_remove(k);
                            }
                            h.shots.push((1.0, *origin, *id, false));
                        }
                    }
                }
                // putukan sa malapit: arko kahit malayo sa atin ang tama. Ang dumadaang bala ay hawak ng `whizzes`
                if s.me.is_some() && d < 70.0 {
                    h.close(*origin, 0.7);
                }
            }
            ServerMsg::Plane { cargo: true, .. } => {
                sfx.play("start", 0.4, None);
                h.center = (6.0, "SUPPLY CRATE INBOUND".into(), "Watch for the red parachute".into());
            }
            ServerMsg::Crate { k, .. } if k.tank && !k.open && !k.landed(s.now()) => {
                sfx.play("alarm", 0.35, None);
                h.center = (7.0, "A TANK IS DROPPING".into(), "Get there first! Gold box on the map (M)".into());
            }
            ServerMsg::Crate { k, .. } if k.air && !k.open && !k.landed(s.now()) => {
                h.center = (6.0, "SUPPLY CRATE DROPPING".into(), "Follow the gold box on the map (M)".into());
            }
            ServerMsg::Boom { pos, .. } if s.me.is_none_or(|m| m.pos.distance(*pos) < 380.0) => {
                if h.shots.len() >= PINGS {
                    h.shots.remove(0);
                }
                h.shots.push((1.0, *pos, 255, true));
            }
            ServerMsg::Hit { killed, .. } => {
                h.hit = 0.16;
                h.hit_kill = *killed;
            }
            ServerMsg::Hurt { from, damage } => {
                if let Some(from) = from {
                    let k = (0..4).min_by(|a, b| h.hurt[*a].0.total_cmp(&h.hurt[*b].0)).unwrap();
                    h.hurt[k] = (1.0, *from);
                }
                h.pain = (h.pain + *damage as f32 / 60.0).min(1.0);
            }
            ServerMsg::Chat { from, squad, text } => {
                if let Ok(l) = log.single() {
                    commands.entity(l).with_children(|p| {
                        p.spawn((Expire(10.0), Text::new(format!("{from}: ")), lib.text(15.0), TextColor(if *squad == s.squad() { GREEN } else { GOLD }), TextShadow { offset: Vec2::ONE, color: Color::BLACK })).with_child((TextSpan::new(text.clone()), lib.text(15.0), TextColor(PAPER)));
                    });
                }
            }
            ServerMsg::Zone(z) if z.stage > 1 && s.royale() => {
                sfx.play("alarm", 0.35, None);
                h.center = (4.0, "NEW ZONE".into(), "Check the white circle on the map (M)".into());
            }
            ServerMsg::Match { phase, .. } => {
                if *was != Some(*phase) {
                    match phase {
                        Phase::Drop => {
                            sfx.play("start", 0.7, None);
                            h.center = (9.0, "CHOOSE WHERE TO DROP".into(), "SPACE to jump   /   M for the map".into());
                        }
                        Phase::Ended(w) => {
                            let win = w.is_some() && *w == Some(s.squad());
                            sfx.play(if win { "win" } else { "lose" }, 0.8, None);
                        }
                        // simula ng laban sa maliit na mapa
                        Phase::Playing if !s.royale() => {
                            sfx.play("start", 0.7, None);
                            if s.laban.laro == Laro::Salakay {
                                h.center = (7.0, if s.squad() == s.laban.attack { "ATTACK" } else { "DEFEND" }.into(), crate::laro::utos(&s));
                            } else if s.laban.laro != Laro::Bomba {
                                h.center = (4.0, s.laban.laro.name().to_uppercase(), s.laban.laro.about().into());
                            }
                        }
                        _ => {}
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

/// Papalitan ba ng baril na ito ang isang dala?
fn swaps(m: &PlayerSim, i: Item) -> bool {
    match i {
        Item::Gun(w) if w.class() == 0 => m.slots[0].is_some() && m.slots[1].is_some(),
        Item::Gun(w) => w.melee() && m.slots[3].is_some_and(|x| x != w),
        _ => false,
    }
}
fn clock(s: f32) -> String {
    let s = s.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn texts(session: Option<Res<Session>>, mut h: ResMut<HudState>, wish: Res<Wish>, isla: Res<Isla>, tutok: Res<crate::lipad::Tutok>, time: Res<Time>, typing: Res<Typing>, mut q: Query<(&T, &mut Text, &mut TextColor)>, mut bar: Query<(&mut Node, &mut BackgroundColor), (With<HpBar>, Without<ActBar>)>, mut act: Query<&mut Node, With<ActBar>>, talk: Res<crate::voice::Talk>, mut only: Query<(&Only, &mut Visibility, Option<&mut BorderColor>)>, mut fps: Local<f32>) {
    let Some(s) = session else { return };
    h.center.0 -= time.delta_secs();
    *fps += (1.0 / time.delta_secs().max(1e-4) - *fps) * 0.05;
    let me = s.me;
    let help = s.fallen();
    let pick = if help.is_none() { looked_at(&s, &wish) } else { None };
    let crate_ = if help.is_none() && pick.is_none() { crate::krate::beside(&s, &wish) } else { None };
    let car = if help.is_none() && pick.is_none() && crate_.is_none() { crate::cars::beside(&s, &wish) } else { None };
    for g in &mut h.got {
        g.0 -= time.delta_secs();
    }
    h.got.retain(|g| g.0 > 0.0);
    h.ride = if me.is_some_and(|m| m.mode == Mode::Ride) { h.ride + time.delta_secs() } else { 0.0 };
    let zone = s.zone.now(s.now());
    let to_go = me.map_or(0.0, |m| Vec2::new(m.pos.x, m.pos.z).distance(s.zone.to.0) - s.zone.to.1);
    let busy = me.and_then(|m| {
        if let Some(x) = crate::laro::ginagawa(&s) {
            return Some(x);
        }
        if let Some((k, x)) = s.helping() {
            return Some((format!("Reviving {}  {:.1}s", s.name(k), (1.0 - x) * REVIVE), x));
        }
        if m.down {
            let blood = s.hp as f32 / 100.0;
            let id = s.id.unwrap_or(255);
            return Some(match s.helps.get(&id) {
                Some((by, t)) => (format!("{} is reviving you  {:.1}s", s.name(*by), (1.0 - s.helped(*t)) * REVIVE), s.helped(*t)),
                None => (format!("Bleeding out  {:.0}s", s.left_of(id, blood)), blood),
            });
        }
        if let Some(c) = m.car.filter(|c| c.kind.armor() && c.rev > 0.0) {
            let k = WeaponId::Kanyon.stats().reload;
            return Some((format!("Loading cannon  {:.1}s", c.rev), 1.0 - c.rev / k));
        }
        if m.heal > 0.0 {
            let k = HEALS[m.heal_kind as usize].0;
            Some((format!("{}  {:.1}s", if m.heal_kind == 0 { "Bandaging" } else { "Healing" }, m.heal), 1.0 - m.heal / k))
        } else if m.reload > 0.0 {
            Some((format!("Reload  {:.1}s", m.reload), 1.0 - m.reload / m.weapon().stats().reload))
        } else {
            None
        }
    });
    let plant = crate::laro::bomba(&s);
    let small = !s.royale();
    for (o, mut v, border) in &mut only {
        let on = match o {
            Only::Alive => me.is_some_and(|m| m.mode == Mode::Walk || m.mode == Mode::Ride),
            Only::Pick => plant.is_some() && busy.is_none() || help.is_some() && s.helping().is_none() || pick.is_some() || car.is_some() || crate_.is_some(),
            Only::Act => busy.is_some(),
            Only::Air => me.is_some_and(|m| m.mode != Mode::Walk),
            Only::Watch => me.is_none() && s.id.is_some(),
            Only::Slot(k) => me.is_some_and(|m| m.slots[*k as usize].is_some()),
        };
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        if let (Only::Slot(k), Some(mut b)) = (o, border) {
            *b = BorderColor::all(if me.is_some_and(|m| m.slot == *k) { GOLD } else { Color::NONE });
        }
    }
    if let (Ok(mut n), Some(b)) = (act.single_mut(), &busy) {
        n.width = percent(b.1 * 100.0);
    }
    let gear = |g: (u8, u16), n: &str, t: &[(f32, u16); 4]| if g.0 > 0 { format!("{n} Lv.{}  {:.0}%", g.0, g.1 as f32 * 100.0 / t[g.0 as usize].1 as f32) } else { format!("No {}", n.to_lowercase()) };
    for (t, mut text, mut c) in &mut q {
        let mut color = None;
        let v = match t {
            T::Hp => if me.is_some_and(|m| m.down) { "DOWNED".into() } else { s.hp.to_string() },
            T::Ammo => match me.and_then(|m| Some((m, m.rounds()?.0))) {
                Some((m, n)) => {
                    color = Some(if n * 4 <= m.weapon().stats().mag { RED } else { PAPER });
                    n.to_string()
                }
                None => me.map_or("-".into(), |m| m.throws().iter().find(|t| t.0 == m.weapon()).map_or("-".into(), |t| t.1.to_string())),
            },
            T::Reserve => me.and_then(|m| m.rounds()).map_or(String::new(), |r| if r.1 == u16::MAX { "BELT".into() } else { r.1.to_string() }),
            T::Weapon if me.is_some_and(|m| m.mount.is_some()) => "Cal .50".into(),
            T::Weapon => me.and_then(|m| m.weapon().stats().ammo).map_or(String::new(), |a| a.name().into()),
            T::Slot(k) => {
                color = Some(if me.is_some_and(|m| m.slot == *k) { PAPER } else { DIM });
                me.and_then(|m| m.slots[*k as usize].map(|w| if *k == 4 { let more = m.throws().iter().filter(|t| t.1 > 0).count() > 1; format!("{}{}  x{}", if more { "< > " } else { "" }, w.stats().name, m.throws().iter().find(|t| t.0 == w).map_or(0, |t| t.1)) } else { w.stats().name.into() })).unwrap_or_default()
            }
            T::Alive if small => s.id.and_then(|i| s.roster.get(&i)).map_or(0, |p| p.deaths).to_string(),
            T::Alive => s.alive.to_string(),
            T::Kills => s.id.and_then(|i| s.roster.get(&i)).map_or(0, |p| p.kills).to_string(),
            T::Vest => me.map_or(String::new(), |m| {
                color = Some(LEVEL[m.vest.0 as usize]);
                gear(m.vest, "Vest", &VEST)
            }),
            T::Helmet => me.map_or(String::new(), |m| {
                color = Some(LEVEL[m.helmet.0 as usize]);
                gear(m.helmet, "Helmet", &HELMET)
            }),
            T::Heals => me.map_or(String::new(), |m| {
                let mut l = vec![];
                if m.heals[0] > 0 { l.push(format!("[6] Bandage {}", m.heals[0])) }
                if m.heals[1] > 0 { l.push(format!("[7] First Aid {}", m.heals[1])) }
                if m.drones > 0 { l.push(format!("[K] FPV Drone {}", m.drones)) }
                l.join("   ")
            }),
            T::Zone => match s.phase {
                Phase::Lobby => {
                    let when = if s.left == WAIT_HOST { if s.room.as_ref().is_some_and(|r| r.host) { "P  Start the match".into() } else { "Waiting for the host".to_string() } } else { format!("{} {}", if small { "Match starts in" } else { "Plane leaves in" }, clock(s.left as f32)) };
                    let people = s.roster.values().filter(|p| !p.bot).count();
                    let when = match crate::laro::arena(&s) { Some(a) => format!("{}   {}\n{when}", s.laban.laro.name(), a.name), None => when };
                    match &s.room {
                        Some(r) => format!("{when}\n{}   {people} players{}{}", r.name, r.code.as_ref().map_or(String::new(), |c| format!("\nCODE  {c}")), if r.host && s.left != WAIT_HOST && s.left > 6 { "\nP  Start now" } else { "" }),
                        None => when,
                    }
                }
                Phase::Ended(_) => format!("Next match in {}", clock(s.left as f32)),
                _ if s.laban.laro == Laro::Salakay => crate::laro::kalagayan(&s),
                _ if s.zone.stage == 0 => String::new(),
                _ if small => {
                    let out = me.is_some_and(|m| Vec2::new(m.pos.x, m.pos.z).distance(zone.0) > zone.1);
                    color = Some(if out { RED } else { PAPER });
                    if out { "OUT OF BOUNDS! GO BACK".into() } else { crate::laro::arena(&s).map_or(String::new(), |a| format!("{}   {}", s.laban.laro.name(), a.name)) }
                }
                _ => {
                    let now = s.now();
                    let out = me.is_some_and(|m| m.mode == Mode::Walk && Vec2::new(m.pos.x, m.pos.z).distance(zone.0) > zone.1);
                    color = Some(if out { RED } else if to_go > 0.0 { BLUE } else { PAPER });
                    let a = if now < s.zone.start as f32 { format!("Zone shrinks in {}", clock((s.zone.start as f32 - now) * DT)) } else if now < s.zone.end as f32 { format!("Zone shrinking  {}", clock((s.zone.end as f32 - now) * DT)) } else { "Final zone".into() };
                    if out { format!("YOU ARE OUTSIDE THE ZONE!   {a}") } else if to_go > 0.0 && me.is_some() { format!("{a}\nDistance to safety: {to_go:.0} m") } else { a }
                }
            },
            T::Center => if h.center.0 > 0.0 { h.center.1.clone() } else { String::new() },
            T::Sub => if h.center.0 > 0.0 { h.center.2.clone() } else { String::new() },
            T::Pick if plant.is_some() => plant.unwrap_or_default().into(),
            T::PickSub if plant.is_some() => {
                color = Some(GOLD);
                format!("Hold F for {:.0} seconds", if s.laban.bomb.site.is_none() { PLANT } else { DEFUSE })
            }
            T::Pick if help.is_some() => format!("Revive {}", s.name(help.unwrap_or(0))),
            T::PickSub if help.is_some() => {
                color = Some(GOLD);
                format!("Hold F for {REVIVE:.0} seconds")
            }
            T::Pick if crate_.is_some() => "Open the supply crate".into(),
            T::PickSub if crate_.is_some() => if crate_.is_some_and(|c| c.1) { "Air drop: RPG or mortar, and Lv.3 gear".into() } else { "Guns, ammo and armor".into() },
            T::Layo => {
                let look = me.filter(|m| m.aim > 0.8 && (m.weapon().stats().scope || m.weapon() == WeaponId::Rpg));
                look.and_then(|m| s.world.raycast(m.eye(), look_dir(wish.yaw + m.punch[1], wish.pitch + m.punch[0]), 900.0, true)).map_or(String::new(), |h| format!("{:.0} m", h.t))
            }
            T::Mortar => match (tutok.0, me) {
                (Some((_, secs, far)), Some(m)) => {
                    let ready = m.reload == 0.0 && m.mag[m.slot.min(2) as usize] > 0;
                    color = Some(if ready { PAPER } else { RED });
                    format!("Range {far:.0} m   flight {secs:.1} s   {}", if ready { "CLICK: fire" } else if m.reload > 0.0 { "Loading..." } else { "No ammo" })
                }
                _ => String::new(),
            },
            T::Pick => match (pick, car) {
                (Some(l), _) if me.is_some_and(|m| swaps(&m, l.item)) => format!("Swap for {}", l.item.name()),
                (Some(l), _) => l.item.name(),
                (_, Some((_, k, hop))) => match hop {
                    Hop::Drive => format!("Drive the {}", k.stats().name),
                    Hop::Ride => format!("Get in the {}", k.stats().name),
                    Hop::Tayo => format!("Flip the {} upright", k.stats().name),
                    Hop::Hang => format!("Hang on the back of the {}", k.stats().name),
                },
                _ => String::new(),
            },
            T::PickSub => match (pick, me) {
                (Some(l), Some(m)) => {
                    let full = m.room(l.item, l.n) == 0;
                    color = Some(if full { RED } else { DIM });
                    match l.item {
                        Item::Gun(w) => if swaps(&m, l.item) {
                            color = Some(GOLD);
                            // ang hawak ang ibababa; kung hindi mahabang baril ang hawak, ang nasa slot 1
                            format!("Drops your {}", m.slots[if w.melee() { 3 } else if m.slot < 2 { m.slot as usize } else { 0 }].map_or("", |w| w.stats().name))
                        } else {
                            w.stats().desc.to_string()
                        },
                        _ if full => "Full, or yours is better".into(),
                        Item::Vest(v) => format!("Damage reduced by {:.0}%", VEST[v as usize].0 * 100.0),
                        Item::Helmet(v) => format!("Head damage reduced by {:.0}%", HELMET[v as usize].0 * 100.0),
                        Item::Medkit => "Full health in 6 seconds".into(),
                        Item::C4 => format!("x{}   sticks; RIGHT CLICK to detonate", l.n),
                        Item::Trip => format!("x{}   aim at a wall or the ground, then click", l.n),
                        Item::Drone => "K to put on the goggles and fly".into(),
                        Item::Bandage => format!("x{}   +15 HP each", l.n),
                        _ => format!("x{}", l.n),
                    }
                }
                _ if car.is_some_and(|c| c.2 == Hop::Hang) => "You can shoot while hanging on".into(),
                _ if car.is_some_and(|c| c.1.armor()) => "WASD   mouse turret   click cannon   right click scope".into(),
                _ if car.is_some_and(|c| c.1 == Ride::Hukay) => "WASD   mouse arm and swing   click bucket strike".into(),
                _ if car.is_some_and(|c| c.1 == Ride::Dozer) => "WASD   click raise or lower the blade".into(),
                _ if car.is_some() => "WASD   SPACE brake   click horn".into(),
                _ => String::new(),
            },
            T::Got => h.got.iter().map(|g| g.1.as_str()).collect::<Vec<_>>().join("\n"),
            T::Voice => {
                let mut l: Vec<String> = talk.heard.iter().map(|i| format!("))) {}", s.name(*i))).collect();
                if talk.talking {
                    l.insert(0, "MIC ON".into());
                }
                if talk.deaf {
                    l.push("Other voices muted (N)".into());
                }
                color = Some(if talk.talking { GOLD } else { GREEN });
                l.join("\n")
            }
            T::Act => busy.as_ref().map_or(String::new(), |b| b.0.clone()),
            T::Air => me.map_or(String::new(), |m| {
                let up = (m.pos.y - isla.0.height(m.pos.x, m.pos.z).max(0.0)).max(0.0);
                match m.mode {
                    Mode::Ride => {
                        let c = m.seat.and_then(|x| s.cars.get(&x.car));
                        let hp = c.map_or(0, |c| c.hp);
                        if hp < 25 {
                            color = Some(RED);
                        } else {
                            color = Some(PAPER);
                        }
let base = format!("{:.0} km/h      Condition {hp}%", c.map_or(0.0, |c| c.now.speed.abs() * 3.6));
                        // mga pindutan: sa unang ilang segundo lang
                        if h.ride > 10.0 {
                            base
                        } else if m.mount.is_some() {
                            format!("{base}      Click  Machine gun      Right click  Aim      R  New belt      E  Seat      F  Exit")
                        } else if m.car.is_none() {
                            format!("{base}      E  Change seat      F  Exit")
                        } else if c.is_some_and(|c| c.now.kind.armor()) {
                            format!("{base}      Mouse  Turret      Click  Cannon      Right click  Scope      SPACE  Brake      E  Seat      F  Exit")
                        } else if c.is_some_and(|c| c.now.kind == Ride::Hukay) {
                            format!("{base}      Mouse  Swing and arm      Click  Bucket strike      Right click  Horn      F  Exit")
                        } else if c.is_some_and(|c| c.now.kind == Ride::Dozer) {
                            format!("{base}      Click  Raise or lower blade      Right click  Horn      E  Seat      F  Exit")
                        } else if c.is_some_and(|c| c.now.kind == Ride::Jeep) {
                            format!("{base}      SPACE  Brake      Click  Horn      Right click  Rev      E  Seat      F  Exit")
                        } else {
                            format!("{base}      SPACE  Brake      Click  Horn      E  Seat      F  Exit")
                        }
                    }
                    Mode::Plane => "SPACE  Jump      M  Map".into(),
                    Mode::Fall => format!("{up:.0} m      {:.0} km/h      {}", m.vel.length() * 3.6, if up < 230.0 { "SPACE  Parachute" } else { "W + look down: faster" }),
                    _ => format!("{up:.0} m      WASD  Steer      CTRL  Drop faster"),
                }
            }),
            T::Watch if small && s.balik.is_some() && s.phase == Phase::Playing => format!("Respawn in {:.0}      Pick a loadout with 1 to 8", ((s.balik.unwrap_or(0) as f32 - s.now()) * DT).max(0.0).ceil()),
            T::Watch => if s.phase == Phase::Lobby { String::new() } else { s.watch.map_or("Waiting for the next match".into(), |w| format!("Watching {}      ESC to leave", s.name(w))) },
            T::Net => format!("{:.0} FPS   {} ms   loss {:.0}%", *fps, s.ping(), s.loss() * 100.0),
            T::Hint => if s.phase == Phase::Lobby { "F pick up / enter   SPACE jump or vault   CTRL crouch   Z prone   SHIFT sprint\nH heal   V voice   N mute   M map   TAB scoreboard   T chat   ESC menu".into() } else { String::new() },
            T::Say => if typing.chat { format!("Say: {}_", typing.text) } else { String::new() },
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
        c.0 = if s.hp <= 30 || me.is_some_and(|m| m.down) { RED } else if s.hp < 75 { Color::srgb(0.95, 0.80, 0.52) } else { PAPER };
    }
}

#[allow(clippy::type_complexity)]
pub fn marks(
    session: Option<Res<Session>>, wish: Res<Wish>, feel: Res<crate::view::Feel>, time: Res<Time>, mut h: ResMut<HudState>, win: Query<&Window>, scale: Res<UiScale>, cam: Query<&Projection, With<MainCam>>,
    mut cross: Query<(&Cross, &mut Node, &mut Visibility)>,
    mut vis: ParamSet<(
        Query<&mut Visibility, (With<Dot>, Without<Cross>)>, Query<&mut Visibility, (With<ScopeUi>, Without<Cross>)>,
        Query<(&mut Visibility, &Children), (With<HitMark>, Without<Cross>)>, Query<(&HurtMark, &mut Visibility, &mut UiTransform, &Children), Without<Cross>>,
        Query<(&NearMark, &mut Visibility, &mut UiTransform, &Children), Without<Cross>>,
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
    let height = win.single().map_or(720.0, |w| w.height()) / scale.0;
    let gap = me.map_or(0.0, |m| m.spread_deg().to_radians().tan() / (fov / 2.0).tan() * height / 2.0).clamp(3.0, 90.0);
    let walk = me.is_some_and(|m| m.mode == Mode::Walk && !m.swimming() && m.vault.is_none() || m.mode == Mode::Ride && m.car.is_none());
    let show = walk && me.is_some_and(|m| !m.down) && s.helping().is_none() && gun.is_some_and(|g| (!g.stats().scope || g == WeaponId::Dm14) && !g.melee() && g != WeaponId::Mortar) && (aim < 0.5 || feel.back > 0.5);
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
        v.set_if_neq(on(feel.back < 0.5 && aim > 0.7 && gun.is_some_and(|g| crate::rig::marks(g).optic) && me.is_some_and(|m| m.reload == 0.0)));
    }
    for mut v in &mut vis.p1() {
        v.set_if_neq(on(aim > 0.85 && gun.is_some_and(|g| g.stats().scope)));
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
    for (m, mut v, mut t, kids) in &mut vis.p4() {
        let e = &mut h.near[m.0];
        e.0 -= dt * 0.75;
        v.set_if_neq(on(e.0 > 0.0));
        let d = e.1 - here;
        t.rotation = Rot2::radians(d.x.atan2(-d.z) + wish.yaw);
        for k in kids {
            if let Ok(mut b) = bg.get_mut(*k) {
                b.0 = GOLD.with_alpha((e.0 * 1.3).clamp(0.0, 1.0) * 0.75);
            }
        }
    }
    if let Ok(mut b) = vig.single_mut() {
        let low = if me.is_some_and(|m| m.down) { 0.42 + 0.10 * (time.elapsed_secs() * 6.0).sin() } else if me.is_some() && s.hp <= 30 { 0.25 + 0.1 * (time.elapsed_secs() * 5.0).sin() } else { 0.0 };
        b.color = RED.with_alpha((h.pain * 0.26).max(low * 0.8));
    }
}

/// Compass, maliit at malaking mapa, zone, eroplano at mga kakampi.
pub fn maps(
    session: Option<Res<Session>>, wish: Res<Wish>, tutok: Res<crate::lipad::Tutok>,
    (mut big_img, mut names, mut tag): (Query<&mut ImageNode, With<BigImage>>, Query<&mut Visibility, (With<Lugar>, Without<BigUi>, Without<Tick>, Without<Pin>, Without<PingTick>)>, Query<&mut Text, With<AliveTag>>), mut big: ResMut<BigMap>, mut h: ResMut<HudState>, time: Res<Time>, mut pings: Query<(&PingTick, &mut Node, &mut Visibility, &mut BackgroundColor), (Without<Tick>, Without<Pin>, Without<MiniImage>, Without<BigUi>)>, cam: Query<&GlobalTransform, With<MainCam>>, mut ticks: Query<(&Tick, &mut Node, &mut Visibility), (Without<MiniImage>, Without<Pin>)>,
    mut mini: Query<&mut Node, (With<MiniImage>, Without<Pin>)>, mut ui: Query<&mut Visibility, (With<BigUi>, Without<Tick>, Without<Pin>)>, mut pins: Query<(&Pin, &mut Node, &mut Visibility, Option<&mut UiTransform>, Option<&mut BackgroundColor>, Option<&mut BorderColor>), Without<Tick>>,
) {
    let Some(s) = session else {
        big.0 = false;
        return;
    };
    let dt = time.delta_secs();
    for x in &mut h.shots {
        x.0 -= dt / if x.3 { 3.5 } else { 2.4 };
    }
    h.shots.retain(|x| x.0 > 0.0);
    for x in &mut h.downs {
        x.0 -= dt;
    }
    h.downs.retain(|x| x.0 > 0.0);
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut ui {
        v.set_if_neq(on(big.0));
    }
    let watched = s.watch.and_then(|w| s.remotes.get(&w)).and_then(|r| r.now);
    let (here, yaw) = match (s.me, watched) {
        (Some(m), _) => (m.pos, wish.yaw),
        (_, Some(v)) => (v.pos, v.yaw),
        _ => (cam.single().map_or(Vec3::ZERO, |c| c.translation()), wish.yaw),
    };
    let to = s.zone.to;
    let arena = crate::laro::arena(&s);
    for (t, mut n, mut v) in &mut ticks {
        // hilaga = -z; lumalaki ang degrees pakanan
        let bearing = if t.0 >= 0 { (t.0 as f32).to_radians() } else { (to.0.x - here.x).atan2(-(to.0.y - here.z)) };
        let d = bearing + yaw;
        let d = d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU;
        let half = if t.0 >= 0 { 20.0 } else { 4.0 };
        let hide = t.0 < 0 && (arena.is_some() || s.zone.stage == 0 || Vec2::new(here.x, here.z).distance(to.0) < to.1);
        v.set_if_neq(on(d.abs() < 1.1 && !hide));
        n.left = px(210.0 + d.to_degrees() * 4.0 - half);
    }
    // pulang guhit sa compass: direksyon ng mga putok
    for (t, mut n, mut v, mut c) in &mut pings {
        let Some((left, at, _, boom)) = h.shots.get(t.0).copied() else {
            v.set_if_neq(Visibility::Hidden);
            continue;
        };
        let d = (at.x - here.x).atan2(-(at.z - here.z)) + yaw;
        let d = d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU;
        // nasa likod: nakadikit sa dulo ng compass
        v.set_if_neq(Visibility::Inherited);
        n.left = px(210.0 + (d.to_degrees() * 4.0).clamp(-205.0, 205.0) - 2.5);
        c.0 = if boom { GOLD } else { RED }.with_alpha((left * 1.6).min(1.0));
    }
    // sa maliit na mapa ay mas malapit ang tanaw
    let near = if arena.is_some() { MINI_SMALL } else { MINI_R };
    let k = MINI / 2.0 / near;
    for mut n in &mut mini {
        (n.width, n.height) = (px(MAP * k), px(MAP * k));
        n.left = px(MINI / 2.0 - (here.x + MAP / 2.0) * k);
        n.top = px(MINI / 2.0 - (here.z + MAP / 2.0) * k);
    }
    // malaking mapa: ang arena lang ang ipinapakita
    let (big_mid, big_w) = arena.map_or((Vec2::ZERO, MAP), |a| (a.mid, a.r * 2.3));
    for mut i in &mut big_img {
        let r = arena.is_some().then(|| Rect::from_center_size(big_mid + MAP / 2.0, Vec2::splat(big_w)));
        if i.rect != r { i.rect = r; }
    }
    for mut v in &mut names { v.set_if_neq(on(arena.is_none())); }
    for mut t in &mut tag { let n = if s.royale() { "ALIVE" } else { "DEATHS" }; if t.0 != n { t.0 = n.into(); } }
    let now = s.zone.now(s.now());
    let plane = s.plane_now();
    let mates: Vec<_> = s.roster.values().filter(|p| s.mate(p.id)).filter_map(|p| s.remotes.get(&p.id).and_then(|r| r.now)).filter(|v| v.flags & F_ALIVE != 0).collect();
    for (p, mut n, mut v, tf, bg, edge) in &mut pins {
        let (is_big, aim) = (p.on == Map::Big, tutok.0.map(|t| t.0));
        let active = match p.on { Map::Mini => true, Map::Big => big.0, Map::Mortar => aim.is_some() };
        // gitna at sukat ng mapang ito
        let (mid, side, k, reach) = if p.on == Map::Mortar { (aim.unwrap_or(here), TUTOK, TUTOK / 2.0 / TUTOK_R, TUTOK_R) } else { (here, MINI, k, near) };
        // pwesto: metro papunta sa px (maliit) o porsiyento (malaki)
        let at = |x: f32, z: f32| if is_big { (percent(((x - big_mid.x) / big_w + 0.5) * 100.0), percent(((z - big_mid.y) / big_w + 0.5) * 100.0)) } else { (px(side / 2.0 + (x - mid.x) * k), px(side / 2.0 + (z - mid.z) * k)) };
        // lampas sa gilid ng maliit na mapa: idikit sa gilid
        let clamp = |x: f32, z: f32| {
            let (dx, dz) = (x - mid.x, z - mid.z);
            let m = dx.abs().max(dz.abs()) / (reach * 0.95);
            if is_big || m <= 1.0 { (x, z, false) } else { (mid.x + dx / m, mid.z + dz / m, true) }
        };
        let mut show = active;
        let place = |n: &mut Node, x: f32, z: f32, half: f32| {
            (n.left, n.top) = at(x, z);
            n.margin = UiRect { left: px(-half), top: px(-half), ..default() };
        };
        match p.what {
            What::Me => {
                show &= s.me.is_some() || watched.is_some();
                let (x, z, _) = clamp(here.x, here.z);
                place(&mut n, x, z, 6.0);
                if let Some(mut t) = tf {
                    t.rotation = Rot2::radians(-yaw);
                }
            }
            What::Mate(i) => match mates.get(i as usize) {
                Some(m) => {
                    // nakadown: pula, at nakadikit sa gilid ng mapa kapag malayo
                    let down = m.flags & F_DOWN != 0;
                    let (x, z) = if down { let c = clamp(m.pos.x, m.pos.z); (c.0, c.1) } else { (m.pos.x, m.pos.z) };
                    place(&mut n, x, z, 4.5);
                    if let Some(mut c) = bg {
                        c.set_if_neq(BackgroundColor(if down { RED } else { GREEN }));
                    }
                }
                None => show = false,
            },
            What::Ping(i) => match h.shots.get(i as usize).copied() {
                Some((left, a, _, boom)) => {
                    let (x, z, edge) = clamp(a.x, a.z);
                    let mut half = if edge { 3.5 } else { 5.0 };
                    // bagong putok: lumalaki saglit
                    half += (left - 0.86).max(0.0) * 18.0;
                    (n.width, n.height) = (px(half * 2.0), px(half * 2.0));
                    place(&mut n, x, z, half);
                    if let Some(mut c) = bg {
                        c.0 = if boom { GOLD } else { RED }.with_alpha((left * 1.6).min(1.0));
                    }
                }
                None => show = false,
            },
            What::Down(i) => match h.downs.get(i as usize) {
                Some((_, a, _)) => place(&mut n, a.x, a.z, 0.0),
                None => show = false,
            },
            What::Crate(i) => {
                // mga hulog lang ng eroplano na hindi pa nabubuksan; ang mga nakalapag na ay hahanapin mo
                let mut l: Vec<_> = s.crates.iter().filter(|c| c.1.air && !c.1.open).collect();
                l.sort_by_key(|c| std::cmp::Reverse(c.1.tick));
                match l.get(i as usize) {
                    Some((_, c)) => {
                        let (x, z, _) = clamp(c.pos.x, c.pos.z);
                        place(&mut n, x, z, 6.5);
                    }
                    None => show = false,
                }
            }
            What::Punto(i) => {
                let l = s.laban;
                let k = i as usize;
                let p = if l.laro == Laro::Salakay {
                    // kupas ang mga lugar na hindi pa o hindi na pinaglalabanan
                    let w = l.salakay;
                    (s.phase == Phase::Playing && k < LUGAR && (is_big || w.bukas(k))).then(|| (s.world.bandila[k], crate::laro::kulay(&s, w.puntos[k].owner).with_alpha(if w.bukas(k) { 1.0 } else { 0.45 })))
                } else { arena.and_then(|a| match l.laro {
                    Laro::Abc if k < 3 => Some((a.points[k], l.points[k].owner.map_or(PAPER, |o| if o == s.squad() { BLUE } else { RED }))),
                    Laro::Bomba if k < 2 => Some((a.sites[k], if l.bomb.site == Some(i) { RED } else { GOLD })),
                    Laro::Bomba if k == 3 && s.phase == Phase::Playing && l.bomb.site.is_none() && l.bomb.carrier.is_none() && s.squad() == l.attack => Some((unpack_pos(l.bomb.pos), GOLD)),
                    _ => None,
                }) };
                match p {
                    Some((a, c)) => {
                        let (x, z, _) = clamp(a.x, a.z);
                        place(&mut n, x, z, 9.0);
                        if let Some(mut b) = edge { b.set_if_neq(BorderColor::all(c)); }
                    }
                    None => show = false,
                }
            }
            What::Target => {
                let r = WeaponId::Mortar.stats().blast.map_or(8.0, |b| b.0) * k;
                (n.width, n.height) = (px(r * 2.0), px(r * 2.0));
                place(&mut n, mid.x, mid.z, r);
            }
            What::Now | What::Next => {
                let (c, r) = if p.what == What::Now { now } else { s.zone.to };
                show &= s.zone.stage > 0 && r > 0.6 && (p.what == What::Now || arena.is_none());
                (n.left, n.top) = at(c.x - r, c.y - r);
                let w = if is_big { percent(r * 2.0 / big_w * 100.0) } else { px(r * 2.0 * k) };
                (n.width, n.height) = (w, w);
            }
            What::Plane => match plane {
                Some((a, _)) => place(&mut n, a.x, a.z, 5.0),
                None => show = false,
            },
            What::Path => match plane.filter(|_| is_big) {
                Some((a, d)) => {
                    // mula sa eroplano hanggang gilid ng mapa
                    let len = MAP * 0.7;
                    let m = a + d * len / 2.0;
                    (n.left, n.top) = at(m.x - len / 2.0, m.z);
                    n.width = percent(len / MAP * 100.0);
                    if let Some(mut t) = tf {
                        t.rotation = Rot2::radians(d.z.atan2(d.x));
                    }
                }
                None => show = false,
            },
        }
        v.set_if_neq(on(show));
    }
}

impl HudState {
    /// Gaano kasakit ngayon (0-1).
    pub fn pain(&self) -> f32 {
        self.pain
    }
}
/// Nakaayos ang UI para sa 1280x720; paliitin kapag mas maliit ang window.
pub fn fit(win: Query<&Window>, mut scale: ResMut<UiScale>) {
    let Ok(w) = win.single() else { return };
    let s = (w.width() / 1280.0).min(w.height() / 720.0).clamp(0.4, 1.0);
    if (s - scale.0).abs() > 0.005 {
        scale.0 = s;
    }
}

/// Pangalan sa ulo: laging kita ang kakampi; ang kalaban ay kapag natutukan lang nang malapitan.
pub fn tags(win: Query<&Window>, session: Option<Res<Session>>, scale: Res<UiScale>, cam: Query<(&Camera, &GlobalTransform), With<MainCam>>, soldiers: Query<&Soldier>, mut q: Query<(&Tag, &mut Node, &mut Visibility, &mut Text, &mut TextColor)>) {
    let (Some(s), Ok((c, ct))) = (session, cam.single()) else { return };
    let eye = ct.translation();
    let fwd = ct.forward().as_vec3();
    for (t, mut n, mut v, mut text, mut col) in &mut q {
        let id = t.0 as u8;
        let mut show = false;
        if Some(id) != s.id
            && let (Some(r), Some(info)) = (s.remotes.get(&id).and_then(|r| r.now), s.roster.get(&id))
            && r.flags & F_ALIVE != 0
        {
            let mate = s.mate(id);
            let d = r.pos.distance(eye);
            let aimed = || d < 60.0 && s.me.is_some() && hit_player(eye, fwd, &Pose { pos: r.pos, yaw: r.yaw, crouch: r.crouch, prone: r.prone, down: r.flags & shared::net::F_DOWN != 0, tail: 0.0 }).is_some_and(|h| s.world.raycast(eye, fwd, h.0, true).is_none());
            // sa Invasion, marami ang kakampi: ang malalapit lang ang may pangalan
            let near = s.laban.laro != Laro::Salakay || d < 90.0;
            if (mate && near || aimed()) && let Some(sd) = soldiers.iter().find(|x| x.id == id) && let Ok(p) = c.world_to_viewport(ct, sd.head) {
                show = true;
                // mas maliit ang camera kaysa sa window kapag binabaan ang render scale
                let k = c.logical_viewport_size().map_or(1.0, |v| win.single().map_or(1.0, |w| w.width() / v.x));
                let p = p * k / scale.0;
                let down = r.flags & F_DOWN != 0;
                let name = if mate && down { format!("{}  DOWN {:.0}s  {:.0} m", info.name, s.left_of(id, r.blood), d) } else if mate { format!("{}  {:.0} m", info.name, d) } else if down { format!("{}  DOWN", info.name) } else { info.name.clone() };
                (n.left, n.top) = (px(p.x - name.len() as f32 * 3.4), px(p.y - 16.0));
                if text.0 != name {
                    text.0 = name;
                }
                col.0 = if mate && !down { GREEN.with_alpha(0.9) } else { RED };
            }
        }
        v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Bilog sa kung saan talaga tatama ang kanyon; humahabol sa tingin habang umiikot ang turret.
pub fn kanyon(win: Query<&Window>, session: Option<Res<Session>>, scale: Res<UiScale>, cam: Query<(&Camera, &GlobalTransform), With<MainCam>>, mut q: Query<(&mut Node, &mut Visibility, &mut BorderColor), With<Kanyon>>) {
    let (Some(s), Ok((c, ct)), Ok((mut n, mut v, mut b))) = (session, cam.single(), q.single_mut()) else { return };
    let car = s.me.and_then(|m| m.car).filter(|c| c.kind.armor());
    let id = s.me.and_then(|m| m.seat).map(|x| x.car);
    let at = car.and_then(|k| {
        let (from, dir) = k.muzzle();
        // lipad ng bala hanggang tumama
        let mut f = Bala::new(WeaponId::Kanyon, from, dir);
        let mut hit = from + dir * 300.0;
        while !f.spent() && f.far < 700.0 {
            let (p, d, len) = f.step();
            hit = p + d * len;
            if let Some(h) = s.world.raycast(p, d, len, true) {
                hit = p + d * h.t;
                break;
            }
            if let Some(t) = s.cars.iter().filter(|c| Some(*c.0) != id).filter_map(|c| c.1.now.ray(p, d, len)).reduce(f32::min) {
                hit = p + d * t;
                break;
            }
        }
        c.world_to_viewport(ct, hit).ok()
    });
    v.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let (Some(p), Some(k)) = (at, car) {
        let z = c.logical_viewport_size().map_or(1.0, |v| win.single().map_or(1.0, |w| w.width() / v.x));
        let p = p * z / scale.0;
        (n.left, n.top) = (px(p.x), px(p.y));
        *b = BorderColor::all(if k.rev > 0.0 { RED.with_alpha(0.8) } else { GREEN });
    }
}

/// Scope ng tanke habang nakapindot ang kanang click.
pub fn silip(session: Option<Res<Session>>, feel: Res<crate::view::Feel>, wish: Res<Wish>, cam: Query<&GlobalTransform, With<MainCam>>, mut ui: Query<&mut Visibility, With<TankUi>>, mut far: Query<&mut Text, With<TankRange>>, mut hull: Query<&mut UiTransform, With<TankHull>>) {
    let (Some(s), Ok(mut v)) = (session, ui.single_mut()) else { return };
    let car = s.me.and_then(|m| m.car).filter(|c| c.kind.armor() && feel.silip > 0.5);
    v.set_if_neq(if car.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let (Some(car), Ok(c)) = (car, cam.single()) else { return };
    let (from, dir) = (c.translation(), c.forward().as_vec3());
    let id = s.me.and_then(|m| m.seat).map(|x| x.car);
    let wall = s.world.raycast(from, dir, 900.0, true).map_or(900.0, |h| h.t);
    let d = s.cars.iter().filter(|c| Some(*c.0) != id).filter_map(|c| c.1.now.ray(from, dir, wall)).fold(wall, f32::min);
    if let Ok(mut t) = far.single_mut() {
        let x = if d > 890.0 { "--- m".to_string() } else { format!("{d:.0} m") };
        if t.0 != x { t.0 = x; }
    }
    if let Ok(mut t) = hull.single_mut() {
        t.rotation = Rot2::radians(wish.yaw - car.yaw);
    }
}

/// Listahan ng mga players (TAB) at ang resulta kapag tapos ka na.
pub fn board(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, session: Option<Res<Session>>, lib: Res<Library>, mut q: Query<(Entity, &mut Visibility), With<Board>>, mut res: Query<(Entity, &mut Visibility), (With<ResultUi>, Without<Board>)>, demo: Option<Res<crate::demo::Demo>>, mut last: Local<(bool, u32, Option<(u8, u8, u16)>)>, time: Res<Time>, mut since: Local<f32>) {
    let (Some(s), Ok((e, mut v)), Ok((re, mut rv))) = (session, q.single_mut(), res.single_mut()) else { return };
    let show = keys.pressed(KeyCode::Tab) || demo.is_some_and(|d| d.board);
    v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    // resulta
    // maliliit na mapa: panalo o talo ang buong panig
    let r = match s.phase {
        Phase::Ended(w) if !s.royale() => Some((if w.is_none() { 0 } else if w == Some(s.squad()) { 1 } else { 2 }, 0, s.id.and_then(|i| s.roster.get(&i)).map_or(0, |p| p.kills))),
        _ => s.result.filter(|_| s.royale()),
    };
    *since = if r.is_some() { *since + time.delta_secs() } else { 0.0 };
    let on = r.is_some() && !show && (*since < 9.0 || matches!(s.phase, Phase::Ended(_)));
    rv.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    if r != last.2 {
        last.2 = r;
        commands.entity(re).despawn_related::<Children>();
        if let Some((place, of, kills)) = r {
            commands.entity(re).with_children(|p| {
                let sh = TextShadow { offset: Vec2::splat(2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.8) };
                if of == 0 {
                    let c = [PAPER, GOLD, RED][place as usize];
                    p.spawn((Text::new(["DRAW", "VICTORY", "DEFEAT"][place as usize]), lib.title(84.0), TextColor(c), sh));
                    let l = s.laban;
                    let top = s.roster.values().max_by_key(|p| (p.kills, u16::MAX - p.deaths));
                    let line = if l.laro == Laro::Salakay { format!("Attackers took {} of {LUGAR} places", l.salakay.kuha.count_ones()) } else if l.laro.teams() { let me = s.squad().min(1) as usize; format!("{} : {}", l.score[me], l.score[1 - me]) } else { top.map_or(String::new(), |t| format!("{} wins with {} kills", t.name, t.kills)) };
                    p.spawn((Text::new(line), lib.title(34.0), TextColor(PAPER), sh));
                    let d = s.id.and_then(|i| s.roster.get(&i)).map_or(0, |p| p.deaths);
                    p.spawn((Text::new(format!("{kills} kills   {d} deaths{}", if l.laro.teams() { top.map_or(String::new(), |t| format!("      Top player: {} ({})", t.name, t.kills)) } else { String::new() })), lib.text(18.0), TextColor(DIM), sh));
                    return;
                }
                p.spawn((Text::new(if place == 1 { "LAST ONE STANDING" } else { "YOUR MATCH IS OVER" }), lib.title(if place == 1 { 34.0 } else { 24.0 }), TextColor(if place == 1 { GOLD } else { PAPER }), sh));
                p.spawn((Text::new(format!("#{place}")), lib.title(92.0), TextColor(if place == 1 { GOLD } else { PAPER }), sh)).with_child((TextSpan::new(format!(" / {of}")), lib.title(34.0), TextColor(DIM)));
                p.spawn((Text::new(format!("{kills} kills")), lib.title(26.0), TextColor(PAPER), sh));
            });
        }
    }
    let rev = s.now() as u32 / 30;
    if !show || (last.0 && last.1 == rev) {
        last.0 = show;
        return;
    }
    (last.0, last.1) = (show, rev);
    commands.entity(e).despawn_related::<Children>();
    let mut l: Vec<_> = s.roster.values().collect();
    let small = !s.royale();
    let teams = s.laban.laro.teams();
    if small { l.sort_by_key(|p| (teams && p.squad != s.squad(), std::cmp::Reverse(p.kills), p.deaths, p.id)) } else { l.sort_by_key(|p| (!p.alive, std::cmp::Reverse(p.kills), p.id)) }
    let cols: Vec<&[&PlayerInfo]> = if teams { let n = l.iter().take_while(|p| p.squad == s.squad()).count(); let (a, b) = l.split_at(n); vec![a, b] } else { l.chunks(20).collect() };
    commands.entity(e).with_children(|p| {
        for (side, col) in cols.into_iter().enumerate() {
            p.spawn((Node { width: px(330), flex_direction: FlexDirection::Column, padding: UiRect::all(px(10)), row_gap: px(1), border: UiRect::top(px(3)), ..default() }, BackgroundColor(Color::srgba(0.03, 0.04, 0.04, 0.86)), BorderColor::all(GOLD))).with_children(|p| {
                let row = |p: &mut ChildSpawnerCommands, cells: [String; 4], c: Color, me: bool| {
                    p.spawn((Node { padding: UiRect::axes(px(6), px(1)), ..default() }, BackgroundColor(if me { Color::srgba(1.0, 1.0, 1.0, 0.13) } else { Color::NONE }))).with_children(|p| {
                        for (k, x) in cells.into_iter().enumerate() {
                            p.spawn(Node { width: px([150, 42, 60, 44][k]), justify_content: if k == 0 { JustifyContent::Start } else { JustifyContent::End }, ..default() }).with_children(|p| { p.spawn((Text::new(x), lib.text(14.0), TextColor(c))); });
                        }
                    });
                };
                if teams {
                    let me = s.squad().min(1) as usize;
                    p.spawn((Text::new({ let t = if side == 0 { me } else { 1 - me }; format!("{}      {}", if side == 0 { "YOUR TEAM" } else { "ENEMY TEAM" }, if s.laban.laro != Laro::Salakay { s.laban.score[t].to_string() } else if t == s.laban.attack as usize { "attacking".into() } else { "defending".into() }) }), lib.title(18.0), TextColor(if side == 0 { BLUE } else { RED })));
                }
                row(p, ["Name".into(), "Kills".into(), if small { "Deaths".into() } else { "".into() }, "Ping".into()], DIM, false);
                for i in col {
                    let c = if !i.alive { DIM.with_alpha(0.55) } else if s.mate(i.id) { GREEN } else { PAPER };
                    row(p, [i.name.clone(), i.kills.to_string(), if small { i.deaths.to_string() } else if i.alive { "Alive".into() } else { "Out".into() }, if i.bot { "-".into() } else { i.ping.to_string() }], c, Some(i.id) == s.id);
                }
            });
        }
    });
}

pub fn chat(mut keys: MessageReader<KeyboardInput>, btn: Res<ButtonInput<KeyCode>>, mut typing: ResMut<Typing>, session: Option<ResMut<Session>>, screen: Res<State<Screen>>) {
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
    }
}
