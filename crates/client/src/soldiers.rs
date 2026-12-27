//! Ibang players: procedural na animation sa ibabaw ng skeleton (takbo, yuko, tutok, tumba).
use crate::assets::{Library, gun_file};
use crate::fx::{Fx, Sfx};
use crate::session::{GameMsg, Session};
use crate::view::{Feel, MainCam, left_hand, marks};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::net::*;
use shared::{RUN, Team, WeaponId};
use std::collections::HashMap;

const BONES: [&str; 16] = [
    "pelvis", "spine", "chest", "head", "arm_r", "fore_r", "hand_r", "arm_l", "fore_l", "hand_l", "thigh_r", "shin_r", "foot_r", "thigh_l", "shin_l", "foot_l",
];
const PARENT: [usize; 16] = [99, 0, 1, 2, 2, 4, 5, 2, 7, 8, 0, 10, 11, 0, 13, 14];

struct Rig {
    e: [Entity; 16],
    /// Posisyon at ikot ng bawat buto sa model space habang nakatayo lang.
    rest: [(Vec3, Quat); 16],
    base: Transform,
}

#[derive(Component)]
pub struct Soldier {
    pub id: u8,
    pub team: Team,
    rig: Option<Rig>,
    phase: f32,
    vel: Vec3,
    last: Vec3,
    dead: f32,
    kick: f32,
    alive: bool,
    crouch: f32,
    gun: Option<(WeaponId, Entity)>,
    stride: f32,
    pub head: Vec3,
    pub muzzle: Vec3,
}

pub fn spawn_soldier(commands: &mut Commands, lib: &Library, id: u8, team: Team, at: Vec3) -> Entity {
    commands
        .spawn((
            Soldier { id, team, rig: None, phase: id as f32, vel: Vec3::ZERO, last: at, dead: 0.0, kick: 0.0, alive: false, crouch: 0.0, gun: None, stride: 0.0, head: at, muzzle: at },
            WorldAssetRoot(lib.soldiers[team.index()].clone()),
            Transform::from_translation(at),
            Visibility::Hidden,
        ))
        .id()
}

pub fn sync(mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, q: Query<(Entity, &Soldier)>) {
    let Some(s) = session else {
        for (e, _) in &q {
            commands.entity(e).despawn();
        }
        return;
    };
    let mut have = HashMap::new();
    for (e, c) in &q {
        if Some(c.id) != s.id && s.roster.get(&c.id).is_some_and(|p| p.team == c.team) {
            have.insert(c.id, e);
        } else {
            commands.entity(e).despawn();
        }
    }
    for p in s.roster.values() {
        if Some(p.id) != s.id && !have.contains_key(&p.id) {
            spawn_soldier(&mut commands, &lib, p.id, p.team, Vec3::new(0.0, -50.0, 0.0));
        }
    }
}

pub fn index(mut q: Query<(Entity, &mut Soldier)>, kids: Query<&Children>, data: Query<(&Name, &Transform, &ChildOf)>, mut commands: Commands, skins: Query<(), With<bevy::mesh::skinning::SkinnedMesh>>) {
    for (root, mut s) in &mut q {
        if s.rig.is_some() {
            continue;
        }
        let mut e = [Entity::PLACEHOLDER; 16];
        for d in kids.iter_descendants(root) {
            if let Ok((n, _, _)) = data.get(d)
                && let Some(i) = BONES.iter().position(|b| *b == n.as_str())
            {
                e[i] = d;
            }
            if skins.contains(d) {
                // gumagalaw ang mga buto kaya mali ang nakatakdang bounding box
                commands.entity(d).insert(bevy::camera::visibility::NoFrustumCulling);
            }
        }
        if e.contains(&Entity::PLACEHOLDER) {
            continue;
        }
        let mut base = Transform::IDENTITY;
        let mut p = data.get(e[0]).map(|d| d.2.parent()).ok();
        while let Some(x) = p.filter(|x| *x != root) {
            let Ok((_, t, up)) = data.get(x) else { break };
            base = *t * base;
            p = Some(up.parent());
        }
        let mut g = [Transform::IDENTITY; 16];
        for i in 0..16 {
            let l = *data.get(e[i]).unwrap().1;
            g[i] = if PARENT[i] == 99 { base * l } else { g[PARENT[i]] * l };
        }
        s.rig = Some(Rig { e, rest: g.map(|t| (t.translation, t.rotation)), base });
    }
}

/// Two-bone IK: posisyon ng siko/tuhod.
fn elbow(a: Vec3, t: Vec3, l1: f32, l2: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = t - a;
    let len = d.length().clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.002);
    let n = d.normalize_or(Vec3::NEG_Y);
    let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let side = (pole - n * pole.dot(n)).normalize_or(Vec3::Z);
    (a + n * x + side * h, a + n * len)
}

pub struct PoseIn {
    pub fwd: f32,
    pub side: f32,
    pub phase: f32,
    pub crouch: f32,
    pub pitch: f32,
    pub air: bool,
    pub dead: f32,
    pub kick: f32,
    pub reload: bool,
    pub weapon: WeaponId,
}

/// Ibinabalik ang posisyon ng bawat buto at ang transform ng baril, sa model space.
fn solve(r: &Rig, i: &PoseIn) -> ([(Vec3, Quat); 16], Transform) {
    let rest = |b: usize| r.rest[b].0;
    let mut q = [Quat::IDENTITY; 16];
    let mut p = [Vec3::ZERO; 16];
    let speed = (i.fwd * i.fwd + i.side * i.side).sqrt();
    let run = (speed / RUN).min(1.2);
    let live = 1.0 - i.dead;
    let d = i.dead * i.dead * (3.0 - 2.0 * i.dead);

    let bounce = (i.phase * 2.0).cos() * 0.03 * run;
    let fall = Quat::from_rotation_x(1.5 * d);
    let hip_y = rest(0).y - 0.02 - 0.36 * i.crouch * live + bounce;
    q[0] = fall * Quat::from_euler(EulerRot::YXZ, i.phase.sin() * 0.1 * run * live, -0.06 * run - 0.18 * i.crouch * live, 0.0);
    p[0] = fall * Vec3::new(0.0, hip_y, 0.0) + Vec3::new(0.0, 0.13 * d, 0.3 * d);
    let bent = 0.34 * i.crouch * live;
    q[1] = q[0] * Quat::from_rotation_x((i.pitch * 0.25) * live - bent * 0.3 - 0.05 * run);
    q[2] = q[0] * Quat::from_euler(EulerRot::YXZ, (-0.18 - i.phase.sin() * 0.13 * run) * live, i.pitch * 0.55 * live - bent * 0.4 - 0.07 * run + 0.05 * i.kick, 0.0);
    q[3] = if i.dead > 0.0 { q[2] * Quat::from_rotation_y(0.5 * d) } else { Quat::from_rotation_x(i.pitch * 0.85) };
    let place = |p: &mut [Vec3; 16], q: &[Quat; 16], b: usize| {
        let a = PARENT[b];
        p[b] = p[a] + q[a] * (rest(b) - rest(a));
    };
    for b in [1, 2, 3, 4, 7, 10, 13] {
        place(&mut p, &q, b);
    }

    // binti
    for (hip, s, off) in [(10usize, 1.0f32, 0.0f32), (13, -1.0, std::f32::consts::PI)] {
        let ph = i.phase + off;
        let (l1, l2) = (rest(hip).distance(rest(hip + 1)), rest(hip + 1).distance(rest(hip + 2)));
        let mut foot = rest(hip + 2);
        if i.dead > 0.0 {
            foot = p[hip] + fall * Vec3::new(0.09 * s * d, -(l1 + l2) * (1.0 - 0.05 * d), -0.05 * s);
        } else {
            let stance = (1.0 - run.min(1.0)) * 0.13 + 0.12 * i.crouch;
            foot.z += -s * stance * -1.0;
            foot.x += s * 0.035;
            let amp = 0.36 * run * (1.0 - 0.35 * i.crouch);
            let dir = if speed > 0.1 { Vec3::new(i.side, 0.0, -i.fwd) / speed } else { Vec3::ZERO };
            foot += dir * ph.sin() * amp;
            foot.y += (ph.cos().max(0.0) * 0.22 + 0.0) * run.min(1.0);
            if i.air {
                foot = rest(hip + 2) + Vec3::new(0.0, 0.2, -0.16 * s + 0.06);
            }
        }
        let pole = q[0] * Vec3::new(0.12 * s, 0.0, -1.0);
        let (knee, end) = elbow(p[hip], foot, l1, l2, pole);
        q[hip] = Quat::from_rotation_arc((rest(hip + 1) - rest(hip)).normalize(), (knee - p[hip]).normalize());
        q[hip + 1] = Quat::from_rotation_arc((rest(hip + 2) - rest(hip + 1)).normalize(), (end - knee).normalize());
        (p[hip + 1], p[hip + 2]) = (knee, end);
        let toe = if i.dead > 0.0 { fall * Quat::from_rotation_x(-0.4 * d) } else { Quat::from_rotation_x((-ph.sin() * i.fwd.signum()).max(0.0) * -0.5 * run) };
        q[hip + 2] = toe;
    }

    // baril at braso
    let aim = Quat::from_rotation_x(i.pitch * 0.95);
    let hold = match i.weapon {
        WeaponId::P12 => Vec3::new(0.02, 0.27, -0.5),
        WeaponId::Bolo => Vec3::new(0.24, 0.06, -0.34),
        WeaponId::Frag => Vec3::new(0.22, 0.2, -0.24),
        WeaponId::Lr7 => Vec3::new(0.095, 0.22, -0.28),
        _ => Vec3::new(0.1, 0.215, -0.3),
    };
    let base = p[2] + Vec3::Y * 0.05;
    let mut gun = Transform { translation: base + aim * (hold - Vec3::Y * 0.1 + Vec3::Z * 0.05 * i.kick) , rotation: aim, scale: Vec3::ONE };
    if i.reload {
        gun.rotation = aim * Quat::from_euler(EulerRot::YXZ, 0.25, 0.3, -0.5);
    }
    if i.weapon == WeaponId::Bolo {
        gun.rotation = aim * Quat::from_rotation_x(1.0 - 1.4 * i.kick);
    }
    if i.dead > 0.0 {
        gun.translation = Vec3::new(0.34 * d, base.y * (1.0 - d) + 0.05, gun.translation.z * (1.0 - d) + 0.55 * d);
        gun.rotation = Quat::from_euler(EulerRot::YXZ, 0.9 * d, 0.0, 1.5 * d);
    }
    let k = marks(i.weapon);
    let right = gun.transform_point(k.grip_r + Vec3::new(0.02, -0.03, 0.085));
    let left = match left_hand(i.weapon) {
        Some(_) if i.reload => gun.transform_point(Vec3::new(-0.02, -0.2, -0.02)),
        Some(_) => gun.transform_point(k.grip_l + Vec3::new(-0.045, -0.05, 0.075)),
        None => p[7] + aim * Vec3::new(-0.05, -0.3, -0.26),
    };
    for (sh, s, mut t) in [(4usize, 1.0f32, right), (7, -1.0, left)] {
        let (l1, l2) = (rest(sh).distance(rest(sh + 1)), rest(sh + 1).distance(rest(sh + 2)));
        if i.dead > 0.0 {
            t = t.lerp(p[sh] + fall * Vec3::new(0.42 * s, 0.05 - 0.2 * s, 0.02), d);
        }
        let (el, end) = elbow(p[sh], t, l1, l2, Vec3::new(0.55 * s, -1.0, 0.15));
        q[sh] = Quat::from_rotation_arc((rest(sh + 1) - rest(sh)).normalize(), (el - p[sh]).normalize());
        q[sh + 1] = Quat::from_rotation_arc((rest(sh + 2) - rest(sh + 1)).normalize(), (end - el).normalize());
        q[sh + 2] = q[sh + 1];
        (p[sh + 1], p[sh + 2]) = (el, end);
    }
    let mut out = [(Vec3::ZERO, Quat::IDENTITY); 16];
    for b in 0..16 {
        out[b] = (p[b], q[b] * r.rest[b].1);
    }
    (out, gun)
}

pub fn animate(
    mut commands: Commands, session: Option<Res<Session>>, time: Res<Time>, lib: Res<Library>, mut q: Query<(Entity, &mut Soldier, &mut Transform, &mut Visibility)>,
    mut nodes: Query<&mut Transform, Without<Soldier>>, mut sfx: Sfx,
) {
    let Some(s) = session else { return };
    let dt = time.delta_secs().max(1e-4);
    for (root, mut c, mut t, mut vis) in &mut q {
        let Some(v) = s.remotes.get(&c.id).and_then(|r| r.now) else { continue };
        let alive = v.flags & F_ALIVE != 0;
        if alive && !c.alive {
            (c.last, c.vel, c.dead) = (v.pos, Vec3::ZERO, 0.0);
        }
        c.alive = alive;
        if !alive {
            c.dead += dt;
        }
        let show = c.rig.is_some() && (alive || (c.dead > 0.0 && c.dead < 3.9 && c.last != Vec3::ZERO));
        vis.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        if !show {
            continue;
        }
        let vel = (v.pos - c.last) / dt;
        if alive {
            let k = 1.0 - (-12.0 * dt).exp();
            c.vel = c.vel + (vel.clamp_length_max(8.0) - c.vel) * k;
            c.last = v.pos;
            t.translation = v.pos;
            t.rotation = Quat::from_rotation_y(v.yaw);
        }
        let flat = Vec3::new(c.vel.x, 0.0, c.vel.z);
        let speed = flat.length();
        c.phase += dt * (speed * 2.05).min(12.5);
        c.crouch += (v.crouch - c.crouch) * (1.0 - (-16.0 * dt).exp());
        c.kick *= (-14.0 * dt).exp();
        let air = v.flags & F_AIR != 0;
        if alive && !air {
            c.stride += speed * dt;
            if c.stride > 2.1 {
                c.stride = 0.0;
                if speed > RUN * 0.6 {
                    sfx.step(Some(v.pos), 0.65, v.pos.y > 1.0);
                }
            }
        }
        let inv = t.rotation.inverse() * flat;
        let input = PoseIn {
            fwd: -inv.z, side: inv.x, phase: c.phase, crouch: c.crouch, pitch: v.pitch, air, dead: (c.dead / 0.55).min(1.0) * if alive { 0.0 } else { 1.0 },
            kick: c.kick, reload: v.flags & F_RELOAD != 0, weapon: v.weapon,
        };
        let rig = c.rig.as_ref().unwrap();
        let (pose, gun) = solve(rig, &input);
        for b in 0..16 {
            let (pp, pr) = if PARENT[b] == 99 { (rig.base.translation, rig.base.rotation) } else { pose[PARENT[b]] };
            if let Ok(mut n) = nodes.get_mut(rig.e[b]) {
                n.translation = pr.inverse() * (pose[b].0 - pp);
                n.rotation = pr.inverse() * pose[b].1;
            }
        }
        c.head = t.transform_point(pose[3].0 + Vec3::Y * 0.4);
        c.muzzle = t.transform_point(gun.transform_point(marks(v.weapon).muzzle));
        match c.gun {
            Some((w, e)) if w == v.weapon => {
                if let Ok(mut n) = nodes.get_mut(e) {
                    *n = gun;
                }
            }
            old => {
                if let Some((_, e)) = old {
                    commands.entity(e).try_despawn();
                }
                let e = commands.spawn((WorldAssetRoot(lib.guns[&v.weapon].clone()), gun, Name::new(gun_file(v.weapon)), ChildOf(root))).id();
                c.gun = Some((v.weapon, e));
            }
        }
    }
}

/// Anino sa paa para nakadikit sa lupa ang itsura kahit walang shadow map (Low).
pub fn blobs(mut commands: Commands, q: Query<Entity, Added<Soldier>>, lib: Res<Library>, mut meshes: ResMut<Assets<Mesh>>, mut mesh: Local<Option<Handle<Mesh>>>) {
    let h = mesh.get_or_insert_with(|| meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(0.5)))).clone();
    for e in &q {
        commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(lib.blob.clone()), NotShadowCaster, Transform::from_xyz(0.0, 0.012, 0.0), ChildOf(e)));
    }
}

/// Putok, tama at pagsabog mula sa server.
pub fn events(mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, mut fx: Fx, mut sfx: Sfx, mut feel: ResMut<Feel>, mut q: Query<&mut Soldier>, cam: Query<&GlobalTransform, With<MainCam>>) {
    let Some(s) = session else {
        msgs.clear();
        return;
    };
    for m in msgs.read() {
        let GameMsg::Net(m) = m else { continue };
        match m {
            ServerMsg::Shot { id, weapon, origin, end, flesh } => {
                let dir = (*end - *origin).normalize_or(Vec3::Z);
                let mut from = *origin;
                if let Some(mut c) = q.iter_mut().find(|c| c.id == *id) {
                    c.kick = 1.0;
                    from = c.muzzle;
                }
                if *weapon == WeaponId::Bolo {
                    sfx.play("swing", 0.7, Some(*origin));
                } else {
                    sfx.play(gun_file(*weapon), 1.0, Some(*origin));
                    fx.flash_world(from, dir);
                    fx.tracer(from, *end);
                }
                if *flesh {
                    fx.blood(*end, dir);
                } else if let Some(h) = s.world.0.raycast(*origin, dir, weapon.stats().range, true) {
                    fx.impact(*end, h.normal, h.surface);
                    sfx.impact(*end, h.surface);
                }
            }
            ServerMsg::Boom { pos } => {
                fx.boom(*pos);
                sfx.play("boom", 1.4, Some(*pos));
                let d = cam.single().map_or(99.0, |c| c.translation().distance(*pos));
                feel.shake = feel.shake.max((1.4 - d / 14.0).clamp(0.0, 1.0));
            }
            ServerMsg::Hurt { damage, .. } => {
                sfx.play("hurt", 0.6, None);
                feel.shake = feel.shake.max((*damage as f32 / 120.0).min(0.6));
            }
            ServerMsg::Hit { part, killed } => {
                sfx.play(if *part == shared::Part::Head { "headshot" } else { "hit" }, 0.6, None);
                if *killed {
                    sfx.play("kill", 0.5, None);
                }
            }
            ServerMsg::Match { .. } | ServerMsg::Roster(_) => {}
            _ => {}
        }
    }
}
