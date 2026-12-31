//! Nakalagay na C4 at trip bomb: modelo, alambre, ilaw at tunog; at ang anino ng trip bomb bago ilagay.
use crate::assets::Library;
use crate::fx::Sfx;
use crate::isla::{Isla, Kits, spawn_parts};
use crate::session::{Session, Wish};
use crate::view::MainCam;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use shared::{net::NetBomba, *};

/// Para sa larawan: mga bombang nakalagay kahit walang laban, at kung saan ang anino.
#[derive(Resource, Default)]
pub struct Tanghal(pub Vec<NetBomba>, pub Option<(Vec3, Vec3)>);

#[derive(Component)]
pub struct Nakalagay {
    b: NetBomba,
    led: Entity,
    /// Oras hanggang sa susunod na bip.
    bip: f32,
}
#[derive(Component)]
pub struct Anino(u8);

pub struct Gamit {
    rod: Handle<Mesh>,
    dot: Handle<Mesh>,
    halo: Handle<Mesh>,
    wire: Handle<StandardMaterial>,
    tulos: Handle<StandardMaterial>,
    /// Pula: kalaban; berde: sa squad mo.
    led: [Handle<StandardMaterial>; 2],
    ghost: Handle<StandardMaterial>,
    /// Huling tumunog na inilagay.
    seen: u16,
}

/// Butas ng singsing sa harap ng trip bomb, kung saan lumalabas ang alambre.
const SINGSING: Vec3 = Vec3::new(0.0, 0.010, 0.036);

/// Harap ng modelo (+Z) sa direksyong ito, nakatayo hangga't kaya.
fn harap(n: Vec3) -> Quat {
    let up = if n.y.abs() > 0.95 { Vec3::NEG_Z } else { Vec3::Y };
    let x = up.cross(n).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, n.cross(x), n))
}
fn rod(a: Vec3, b: Vec3, r: f32) -> Transform {
    let d = b - a;
    let l = d.length().max(1e-3);
    Transform { translation: (a + b) / 2.0, rotation: Quat::from_rotation_arc(Vec3::Y, d / l), scale: Vec3::new(r, l, r) }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync(
    mut commands: Commands, session: Option<Res<Session>>, tanghal: Option<Res<Tanghal>>, lib: Res<Library>, kits: Res<Kits>, isla: Res<Isla>, wish: Res<Wish>, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>,
    mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut g: Local<Option<Gamit>>, mut q: Query<(Entity, &mut Nakalagay, &mut Transform)>, mut vis: Query<(&mut Visibility, Option<&Anino>, &mut Transform), Without<Nakalagay>>,
    ghosts: Query<Entity, With<Anino>>, mut sfx: Sfx,
) {
    if !kits.ready() {
        return;
    }
    let g = g.get_or_insert_with(|| Gamit {
        rod: meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(6)),
        dot: meshes.add(Sphere::new(0.0042).mesh().ico(2).unwrap()),
        halo: meshes.add(Cuboid::new(0.080, 0.080, 0.040)),
        wire: mats.add(StandardMaterial { base_color: Color::srgb(0.62, 0.62, 0.60), metallic: 0.85, perceptual_roughness: 0.30, ..default() }),
        tulos: mats.add(StandardMaterial { base_color: Color::srgb(0.10, 0.11, 0.08), metallic: 0.3, perceptual_roughness: 0.65, ..default() }),
        led: [LinearRgba::rgb(700.0, 6.0, 3.0), LinearRgba::rgb(6.0, 520.0, 40.0)].map(|c| mats.add(StandardMaterial { base_color: Color::BLACK, emissive: c, ..default() })),
        ghost: mats.add(StandardMaterial { base_color: Color::linear_rgba(0.15, 1.5, 0.45, 0.75), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Blend, depth_bias: 40.0, ..default() }),
        seen: 0,
    });
    let empty = vec![];
    let list = session.as_ref().map(|s| &s.bomba).or(tanghal.as_ref().map(|t| &t.0)).unwrap_or(&empty);
    let ear = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let sq = |id: u8| session.as_ref().and_then(|s| s.roster.get(&id)).map(|p| p.squad);
    let ours = |b: &NetBomba| session.as_ref().is_some_and(|s| s.id == Some(b.by) || sq(b.by).is_some() && sq(b.by) == s.id.and_then(sq));
    // nakadikit sa sasakyan: sumasabay sa galaw nito
    let place = |b: &NetBomba| {
        let (a, n) = match b.car.and_then(|c| session.as_ref()?.cars.get(&c)) {
            Some(c) => (c.now.pos + c.now.rot() * b.a, c.now.rot() * b.n),
            None => (b.a, b.n),
        };
        if b.c4 {
            Transform::from_translation(a + n * 0.016).with_rotation(harap(n))
        } else {
            let d = (b.b - b.a).normalize_or(n);
            Transform::from_translation(a + if n.y < 0.6 { n * -0.030 } else { Vec3::ZERO }).with_rotation(harap(d))
        }
    };
    let mut have = std::collections::HashSet::new();
    for (e, mut n, mut t) in &mut q {
        let Some(b) = list.iter().find(|b| b.id == n.b.id && b.by == n.b.by) else {
            commands.entity(e).despawn();
            continue;
        };
        have.insert(b.id);
        if b.car.is_some() {
            *t = place(b);
        }
        n.bip -= time.delta_secs();
        if n.bip <= 0.0 {
            n.bip = if b.c4 { 1.6 } else { 2.6 };
            if t.translation.distance_squared(ear) < 400.0 {
                sfx.far("bip", if b.c4 { 0.20 } else { 0.10 }, t.translation, 2.6);
            }
        }
        // kislap ng ilaw kasabay ng bip
        if let Ok((mut v, ..)) = vis.get_mut(n.led) {
            v.set_if_neq(if n.bip > if b.c4 { 1.42 } else { 2.42 } || tanghal.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    for b in list.iter().filter(|b| !have.contains(&b.id)) {
        let t = place(b);
        let root = commands.spawn((t, Visibility::Inherited)).id();
        spawn_parts(&mut commands, &lib, &kits, if b.c4 { "c4_lo" } else { "trip_lo" }, root, 0);
        let at = if b.c4 { Vec3::new(0.017, -0.0085, 0.030) } else { Vec3::new(0.028, 0.024, 0.0185) };
        let led = commands.spawn((Mesh3d(g.dot.clone()), MeshMaterial3d(g.led[ours(b) as usize].clone()), NotShadowCaster, Transform::from_translation(at), Visibility::Hidden, ChildOf(root))).id();
        if !b.c4 {
            // alambre at mga tulos, ayon sa lugar ng ugat
            let inv = t.rotation.inverse();
            let local = |p: Vec3| inv * (p - t.translation);
            let mut stick = |a: Vec3, z: Vec3, r: f32, m: &Handle<StandardMaterial>, shade: bool| {
                let mut e = commands.spawn((Mesh3d(g.rod.clone()), MeshMaterial3d(m.clone()), rod(local(a), local(z), r), ChildOf(root)));
                if !shade {
                    e.insert(NotShadowCaster);
                }
            };
            let eye = t.transform_point(SINGSING);
            stick(eye, b.b, 0.0028, &g.wire, false);
            let w = &isla.0;
            let ground = |p: Vec3| w.floor(p, 0.04, p.y + 0.05);
            if b.n.y > 0.6 {
                let y = ground(b.a);
                for s in [-0.023f32, 0.023] {
                    let p = t.transform_point(Vec3::new(s, -0.044, 0.0));
                    stick(p, p.with_y(y - 0.05), 0.0045, &g.tulos, true);
                }
            }
            // sa dulo: tulos sa lupa, o turnilyo kung pader
            if w.raycast(b.b - (b.b - b.a).normalize_or(Vec3::Y) * 0.05, (b.b - b.a).normalize_or(Vec3::Y), 0.12, false).is_none() {
                stick(b.b + Vec3::Y * 0.03, b.b.with_y(ground(b.b) - 0.05), 0.0055, &g.tulos, true);
            }
        }
        if session.is_some() && b.id != g.seen {
            sfx.far(if b.c4 { "kabit" } else { "alambre" }, 0.9, t.translation, 7.0);
        }
        g.seen = b.id;
        commands.entity(root).insert(Nakalagay { b: *b, led, bip: 0.9 });
    }

    // anino ng trip bomb habang hawak: berdeng guhit kung saan ito tatayo
    let live = session.as_ref().and_then(|s| s.me).filter(|m| m.weapon() == WeaponId::Trip && m.mode == Mode::Walk && !m.down && m.cooldown == 0.0).and_then(|m| kawad(&isla.0, m.eye(), look_dir(wish.yaw + wish.shift.x, wish.pitch + wish.shift.y))).map(|k| (k.0, k.1));
    let live = tanghal.as_ref().and_then(|t| t.1).or(live);
    if live.is_some() && ghosts.is_empty() {
        for k in 0..3u8 {
            commands.spawn((Anino(k), Mesh3d(if k == 0 { g.rod.clone() } else { g.halo.clone() }), MeshMaterial3d(g.ghost.clone()), NotShadowCaster, NotShadowReceiver, Transform::default(), Visibility::Hidden));
        }
    }
    for e in &ghosts {
        let Ok((mut v, Some(k), mut t)) = vis.get_mut(e) else { continue };
        v.set_if_neq(if live.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((a, b)) = live {
            let far = 0.004 + 0.0012 * a.distance(ear);
            *t = match k.0 {
                0 => rod(a, b, far),
                1 => Transform::from_translation(a).with_rotation(harap((b - a).normalize_or(Vec3::Z))),
                _ => Transform::from_translation(b).with_scale(Vec3::splat(0.35)),
            };
        }
    }
}
