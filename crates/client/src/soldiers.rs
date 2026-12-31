//! Ibang players: hitsura, galaw, baril, vest, helmet, parachute, at mga gamit sa lupa.
use crate::assets::Library;
use crate::fx::{Fx, Sfx};
use crate::isla::{Isla, Kits, spawn_parts};
use crate::lambot::{Falls, Rag};
use crate::rig::{self, Act, Bones, Grips, PoseIn, marks, smooth, solve, stride};
use crate::session::{GameMsg, Session, Wish};
use crate::view::{Feel, MainCam};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use shared::net::*;
use shared::*;
use std::collections::HashMap;

#[derive(Component)]
pub struct Soldier {
    pub id: u8,
    pub look: u8,
    bones: Option<Bones>,
    phase: f32,
    vel: Vec3,
    last: Vec3,
    dead: f32,
    kick: f32,
    alive: bool,
    crouch: f32,
    prone: f32,
    vault: f32,
    /// Pag-akyat: gaano na, at saan ang gilid sa mundo.
    climb: f32,
    ledge: Vec3,
    /// Bwelo at pagbitaw ng ibinabato.
    wind: f32,
    toss: f32,
    aim: f32,
    sprint: f32,
    reload: f32,
    chute: f32,
    step: f32,
    gun: Option<(WeaponId, Entity, Vec<Entity>)>,
    gear: [(u8, Option<Entity>); 2],
    canopy: Option<Entity>,
    /// Bag ng parachute sa likod.
    bag: Option<Entity>,
    /// Goggles ng piloto ng drone.
    salamin: Option<Entity>,
    hair: Vec<Entity>,
    /// Buhok na lampas sa gilid ng helmet: lumalabas lang kapag may helmet.
    laylay: Vec<Entity>,
    /// Sombrero o headband: tinatanggal kapag may helmet.
    hat: Vec<Entity>,
    /// Rolyo ng benda sa kamay at ang nakabalot sa bisig.
    benda: Option<[Entity; 2]>,
    healt: f32,
    pub buhok: Vec<crate::buhok::Kadena>,
    pub katawan: crate::buhok::Katawan,
    /// Dagdag na hangin (para sa mga nakatayong modelo na kunwari'y tumatakbo).
    pub ihip: Vec3,
    galaw: Galaw,
    rag: Option<Box<Rag>>,
    pub head: Vec3,
    pub muzzle: Vec3,
    /// Pareho, mula sa paa ng tauhan.
    dulo: Vec3,
}
/// Mga naiiwan at naiipon sa galaw: arangkada, talon, paglapag, paghabol ng paa, at halo ng dalawang tindig.
struct Galaw {
    vel: Vec3,
    acc: Vec3,
    air: bool,
    fell: f32,
    land: f32,
    /// Direksyon ng mga paa sa mundo; humahakbang kapag lumayo ang tingin.
    paa: f32,
    turn: Option<(f32, f32, f32)>,
    /// Tindig na ipinakita noong huli, at ang pinanggalingan ng kasalukuyang halo.
    last: Option<(rig::Joints, Transform)>,
    from: Option<(rig::Joints, Transform)>,
    halo: f32,
    key: (u8, u8, WeaponId, bool),
}
impl Default for Galaw {
    fn default() -> Self {
        Galaw { vel: Vec3::ZERO, acc: Vec3::ZERO, air: false, fell: 0.0, land: 0.0, paa: f32::NAN, turn: None, last: None, from: None, halo: 1.0, key: (0, 0, WeaponId::Ar4, false) }
    }
}
fn balik(a: f32) -> f32 {
    a - (a / std::f32::consts::TAU).round() * std::f32::consts::TAU
}
impl Soldier {
    fn new(id: u8, look: u8, at: Vec3) -> Soldier {
        Soldier {
            id, look, bones: None, phase: id as f32, vel: Vec3::ZERO, last: at, dead: 0.0, kick: 0.0, alive: false, crouch: 0.0, prone: 0.0, vault: 0.0, climb: 0.0, ledge: Vec3::ZERO, wind: 0.0, toss: 1.0, aim: 0.0, sprint: 0.0, reload: 0.0, chute: 0.0, step: 0.0, gun: None, gear: [(0, None); 2], canopy: None, bag: None, salamin: None, hair: vec![], laylay: vec![], hat: vec![], benda: None, healt: 0.0, galaw: Galaw::default(), rag: None,
            buhok: vec![], katawan: [(Vec3::ZERO, Quat::IDENTITY); 5], ihip: Vec3::ZERO,
            head: at, muzzle: at, dulo: Vec3::Y * 1.3,
        }
    }
    /// Vest o bag sa likod: mas malayo ang bagsak ng buhok.
    pub fn kapal_ng_likod(&self) -> f32 {
        if self.bag.is_some() { 0.15 } else if self.gear[0].0 > 0 { 0.02 } else { 0.0 }
    }
    pub fn helmet(&self) -> bool {
        self.gear[1].0 > 0
    }
    fn female(&self) -> bool {
        LOOKS[self.look as usize].1
    }
}

pub fn spawn_soldier(commands: &mut Commands, lib: &Library, id: u8, look: u8, at: Vec3) -> Entity {
    let look = look.min(LOOKS.len() as u8 - 1);
    commands.spawn((Soldier::new(id, look, at), WorldAssetRoot(lib.people[look as usize].clone()), Transform::from_translation(at), Visibility::Hidden)).id()
}

pub fn sync(mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, q: Query<(Entity, &Soldier), Without<Dummy>>) {
    let Some(s) = session else {
        for (e, _) in &q {
            commands.entity(e).despawn();
        }
        return;
    };
    let mut have = HashMap::new();
    for (e, c) in &q {
        if s.roster.get(&c.id).is_some_and(|p| p.look == c.look) {
            have.insert(c.id, e);
        } else {
            commands.entity(e).despawn();
        }
    }
    // ilan lang bawat frame, at ang mga malapit lang, para walang hinto
    let mut n = 0;
    for p in s.roster.values() {
        if !have.contains_key(&p.id) && s.remotes.get(&p.id).is_some_and(|r| r.now.is_some()) && n < 2 {
            n += 1;
            spawn_soldier(&mut commands, &lib, p.id, p.look, Vec3::new(0.0, -50.0, 0.0));
        }
    }
}

pub fn index(mut q: Query<(Entity, &mut Soldier)>, kids: Query<&Children>, data: Query<(&Name, &Transform, &ChildOf)>, names: Query<&Name>, up: Query<&ChildOf>, mut commands: Commands, skins: Query<(), With<SkinnedMesh>>) {
    for (root, mut s) in &mut q {
        if s.bones.is_some() {
            continue;
        }
        let Some(b) = Bones::find(root, &kids, &data) else { continue };
        for d in kids.iter_descendants(root) {
            if !skins.contains(d) {
                continue;
            }
            let part = std::iter::once(d).chain(up.iter_ancestors(d)).filter_map(|e| names.get(e).ok()).map(|n| n.as_str().to_string()).find(|n| n.starts_with("lod") || n.starts_with("hair") || n.starts_with("laylay") || n.starts_with("hat")).unwrap_or_default();
            // "lod1", "lod1.lakan", "hair2" ...
            let k = part.chars().find_map(|c| c.to_digit(10)).unwrap_or(0).min(2) as usize;
            let far = [0.0, 13.0, 42.0, 900.0];
            commands.entity(d).insert((Aabb::from_min_max(Vec3::new(-1.3, -0.3, -1.3), Vec3::new(1.3, 2.3, 1.3)), VisibilityRange { start_margin: far[k]..far[k], end_margin: far[k + 1]..far[k + 1], use_aabb: false }));
            if part.starts_with("hair") {
                s.hair.push(d);
            } else if part.starts_with("laylay") {
                commands.entity(d).insert(Visibility::Hidden);
                s.laylay.push(d);
            } else if part.starts_with("hat") {
                s.hat.push(d);
            }
        }
        s.buhok = crate::buhok::hanapin(root, &kids, &data, &b.rest);
        s.katawan = crate::buhok::katawan(&b.rest.0, &b.rest);
        s.bones = Some(b);
    }
}

/// Gitna ng goggles mula sa buto ng ulo.
const GOGGLES: Vec3 = Vec3::new(0.0, 0.066, -0.108);
/// Ikabit o palitan ang baril, vest, helmet at parachute.
fn equip(commands: &mut Commands, lib: &Library, kits: &Kits, root: Entity, c: &mut Soldier, w: WeaponId, gear: u8, chute: bool, heal: bool, lipad: bool) {
    if c.gun.as_ref().is_none_or(|g| g.0 != w) {
        if let Some((_, e, _)) = c.gun.take() {
            commands.entity(e).try_despawn();
        }
        let e = commands.spawn((Transform::from_xyz(0.0, 1.0, 0.0), Visibility::Inherited, ChildOf(root))).id();
        spawn_parts(commands, lib, kits, &if w == WeaponId::Drone { "kontrol".to_string() } else { format!("{}_lo", w.stats().file) }, e, 0);
        if w == WeaponId::Molotov {
            commands.entity(e).insert(crate::fx::WickAt);
        }
        c.gun = Some((w, e, vec![]));
    }
    let sex = LOOKS[c.look as usize].0;
    for (k, (name, lv)) in [("vest", gear & 3), ("helmet", gear >> 2 & 3)].into_iter().enumerate() {
        if c.gear[k].0 != lv {
            if let Some(e) = c.gear[k].1.take() {
                commands.entity(e).try_despawn();
            }
            if lv > 0 {
                let e = commands.spawn((Transform::from_xyz(0.0, -9.0, 0.0), Visibility::Inherited, ChildOf(root))).id();
                spawn_parts(commands, lib, kits, &format!("{name}{lv}_{sex}"), e, 0);
                c.gear[k].1 = Some(e);
            }
            c.gear[k].0 = lv;
            if k == 1 {
                // sa ilalim ng helmet, ang "laylay" na lang ang nakikita
                let kita = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
                for h in c.hair.iter().chain(&c.hat) {
                    commands.entity(*h).insert(kita(lv == 0));
                }
                for h in &c.laylay {
                    commands.entity(*h).insert(kita(lv > 0));
                }
            }
        }
    }
    if heal && c.benda.is_none() {
        c.benda = Some(["rolyo".to_string(), format!("nakabenda_{sex}")].map(|n| {
            let e = commands.spawn((Transform::from_scale(Vec3::splat(0.0001)), Visibility::Inherited, ChildOf(root))).id();
            spawn_parts(commands, lib, kits, &n, e, 0);
            e
        }));
        c.healt = 0.0;
    } else if !heal && let Some(e) = c.benda.take() {
        for e in e {
            commands.entity(e).try_despawn();
        }
    }
    if lipad && c.bag.is_none() {
        let e = commands.spawn((Transform::from_xyz(0.0, -9.0, 0.0), Visibility::Inherited, ChildOf(root))).id();
        spawn_parts(commands, lib, kits, &format!("bag_{sex}"), e, 0);
        c.bag = Some(e);
    } else if !lipad && let Some(e) = c.bag.take() {
        commands.entity(e).try_despawn();
    }
    let fly = w == WeaponId::Drone;
    if fly && c.salamin.is_none() {
        let e = commands.spawn((Transform::from_xyz(0.0, -9.0, 0.0), Visibility::Inherited, ChildOf(root))).id();
        spawn_parts(commands, lib, kits, "salamin", e, 0);
        c.salamin = Some(e);
    } else if !fly && let Some(e) = c.salamin.take() {
        commands.entity(e).try_despawn();
    }
    if chute && c.canopy.is_none() {
        let e = commands.spawn((Transform::from_scale(Vec3::splat(0.05)), Visibility::Inherited, ChildOf(root))).id();
        spawn_parts(commands, lib, kits, "parasyut", e, 0);
        c.canopy = Some(e);
        c.chute = 0.0;
    } else if !chute && let Some(e) = c.canopy.take() {
        commands.entity(e).try_despawn();
    }
}

fn put(c: &mut Soldier, pose: &rig::Joints, gun: Transform, nodes: &mut Query<&mut Transform, Without<Soldier>>) {
    let Some(b) = &c.bones else { return };
    c.katawan = crate::buhok::katawan(pose, &b.rest);
    b.apply(pose, nodes);
    if let Some(g) = &c.gun && let Ok(mut n) = nodes.get_mut(g.1) {
        *n = gun;
    }
    for (k, bone) in [rig::CHEST, rig::HEAD].into_iter().enumerate() {
        if let Some(e) = c.gear[k].1 && let Ok(mut n) = nodes.get_mut(e) {
            *n = Transform { translation: pose[bone].0, rotation: pose[bone].1 * b.rest.0[bone].1.inverse(), scale: Vec3::ONE };
        }
    }
    if let Some(e) = c.salamin && let Ok(mut n) = nodes.get_mut(e) {
        let q = pose[rig::HEAD].1;
        *n = Transform { translation: pose[rig::HEAD].0 + q * GOGGLES, rotation: q, scale: Vec3::splat(if c.female() { 0.97 } else { 1.0 }) };
    }
    if let Some(e) = c.bag && let Ok(mut n) = nodes.get_mut(e) {
        *n = Transform { translation: pose[rig::CHEST].0, rotation: pose[rig::CHEST].1 * b.rest.0[rig::CHEST].1.inverse(), scale: Vec3::ONE };
    }
    if let Some(e) = c.benda {
        for (k, t) in rig::benda(&b.rest, pose, smooth(c.healt)).into_iter().enumerate() {
            if let Ok(mut n) = nodes.get_mut(e[k]) {
                *n = t;
            }
        }
    }
    if let Some(e) = c.canopy && let Ok(mut n) = nodes.get_mut(e) {
        // humahaba ang mga tali, saka bumubuka nang may kaunting sobra
        let (up, k) = (smooth(c.chute / 0.38), smooth((c.chute - 0.22) / 0.50));
        let over = 1.0 + 0.10 * rig::pulse(c.chute, 0.58, 0.72, 0.74, 0.98);
        let root = pose[rig::CHEST];
        let lean = pose[0].1 * b.rest.0[0].1.inverse();
        *n = Transform { translation: root.0 + lean * Vec3::new(0.0, 0.10, 0.09), rotation: Quat::IDENTITY.slerp(lean, 0.75), scale: Vec3::new((0.05 + 0.95 * k) * over, 0.12 + 0.88 * up, (0.08 + 0.92 * k) * over) };
    }
}

pub fn animate(
    mut commands: Commands, session: Option<Res<Session>>, time: Res<Time>, lib: Res<Library>, kits: Res<Kits>, grips: Res<Grips>, isla: Res<Isla>, mut q: Query<(Entity, &mut Soldier, &mut Transform, &mut Visibility), Without<Dummy>>,
    mut nodes: Query<&mut Transform, Without<Soldier>>, mut sfx: Sfx, cam: Query<&GlobalTransform, With<MainCam>>, frame: Res<bevy::diagnostic::FrameCount>, falls: Res<Falls>,
) {
    let Some(s) = session else { return };
    let dt = time.delta_secs().max(1e-4);
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let w = &isla.0;
    let mut soft = q.iter().filter(|c| c.1.rag.as_ref().is_some_and(|r| !r.asleep())).count();
    let moving: Vec<Car> = s.cars.values().map(|c| c.now).filter(|c| c.pos.distance_squared(eye) < 14400.0).collect();
    for (root, mut c, mut t, mut vis) in &mut q {
        let c = &mut *c;
        let now = s.remotes.get(&c.id).and_then(|r| r.now);
        // nakasakay: idikit sa sasakyang iginuguhit sa frame na ito
        let ride = now.and_then(|v| v.seat).and_then(|x| Some((s.cars.get(&x.car)?, x.seat)));
        let car = ride.map(|r| (r.0.now, r.1));
        let gunner = car.is_some_and(|c| c.0.gunner(c.1));
        let now = now.map(|v| crate::session::View { weapon: if v.flags & F_FPV != 0 { WeaponId::Drone } else { v.weapon }, pos: car.map_or(v.pos, |c| c.0.seat(c.1)), ..v });
        let Some(v) = now.filter(|_| c.bones.is_some() && kits.ready()) else {
            vis.set_if_neq(Visibility::Hidden);
            c.last = Vec3::ZERO;
            continue;
        };
        let alive = v.flags & F_ALIVE != 0;
        // nasa loob ng tanke ang driver
        if alive && car.is_some_and(|c| c.0.kind.armor() && c.1 == 0) {
            vis.set_if_neq(Visibility::Hidden);
            (c.last, c.rag) = (v.pos, None);
            continue;
        }
        if alive && !c.alive {
            (c.last, c.vel, c.dead) = (v.pos, Vec3::ZERO, 0.0);
        }
        c.alive = alive;
        if !alive {
            c.dead += dt;
        } else if c.rag.as_ref().is_some_and(|r| r.age > 0.5) {
            c.rag = None;
        }
        // malambot na bagsak na ang humahawak sa katawan
        if let Some(r) = &mut c.rag {
            for b in falls.blasts.iter().filter(|b| b.age == 0.0) {
                r.blast(b);
            }
            let near: Vec<Car> = moving.iter().filter(|k| k.pos.distance_squared(r.root()) < 60.0).copied().collect();
            r.step(dt, w, &near);
            let (pose, gun) = r.pose();
            *t = Transform::from_translation(r.root());
            c.head = r.head();
            vis.set_if_neq(Visibility::Inherited);
            equip(&mut commands, &lib, &kits, root, c, v.weapon, v.gear, false, false, false);
            put(c, &pose, gun, &mut nodes);
            continue;
        }
        if c.last == Vec3::ZERO {
            c.last = v.pos;
        }
        vis.set_if_neq(Visibility::Inherited);
        let far = v.pos.distance(eye);
        let mut turn = 0.0;
        let act = if v.flags & F_FALL != 0 { Act::Fall } else if v.flags & F_CHUTE != 0 { Act::Chute } else if v.flags & F_SWIM != 0 { Act::Swim } else { Act::Walk };
        if alive {
            let vel = (v.pos - c.last) / dt;
            c.vel += (vel.clamp_length_max(70.0) - c.vel) * (1.0 - (-12.0 * dt).exp());
            c.last = v.pos;
            t.translation = v.pos;
            t.rotation = Quat::from_rotation_y(v.yaw);
            if let Some((n, _)) = car.filter(|_| gunner) {
                // nakatayo sa hatch ng tanke: umiikot ang buong katawan
                t.rotation = n.rot() * Quat::from_rotation_y(v.yaw - n.yaw);
            } else if let Some((n, k)) = car {
                // pasahero: hanggang 80 degrees lang ang lingon mula sa upuan
                let face = n.facing(k);
                let d = v.yaw - face;
                let d = d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU;
                turn = if k == 0 { 0.0 } else { d.clamp(-1.4, 1.4) };
                t.rotation = n.rot() * Quat::from_rotation_y(face - n.yaw + turn);
            }
        } else {
            // sumunod sa hilig ng lupa ang nakahandusay
            let n = if v.pos.y < w.height(v.pos.x, v.pos.z) + 0.3 { w.normal(v.pos.x, v.pos.z) } else { Vec3::Y };
            let k = smooth(c.dead / 0.8);
            t.translation = Vec3::new(v.pos.x, v.pos.y.min(w.floor(v.pos, 0.1, v.pos.y + 0.3) + (v.pos.y - w.floor(v.pos, 0.1, v.pos.y + 0.3)) * (1.0 - k)), v.pos.z);
            t.rotation = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Y, n), k) * Quat::from_rotation_y(v.yaw);
        }
        let flat = Vec3::new(c.vel.x, 0.0, c.vel.z);
        let speed = flat.length().min(8.0);
        let ease = |a: f32, b: f32, r: f32| a + (b - a) * (1.0 - (-r * dt).exp());
        let on = |f: u16| (v.flags & f != 0) as i32 as f32;
        c.phase += dt * speed.max(if act == Act::Swim { 2.2 } else { 0.0 }) * std::f32::consts::TAU / stride(speed, 0.86);
        c.crouch = ease(c.crouch, if v.flags & F_HELP != 0 { 1.0 } else { v.crouch }, 16.0);
        c.prone = ease(c.prone, v.prone, 16.0);
        if c.prone < 0.01 { c.prone = 0.0 } else if c.prone > 0.99 { c.prone = 1.0 }
        if v.flags & F_VAULT != 0 && c.vault == 0.0 {
            // hanapin ang gilid na hahawakan
            c.climb = 0.0;
            let f = look_dir(v.yaw, 0.0);
            let edge = (2..13).map(|k| v.pos + f * (k as f32 * 0.09)).find_map(|p| { let y = w.floor(p, 0.03, v.pos.y + 1.85); (y > v.pos.y + 0.35).then_some(p.with_y(y)) });
            c.ledge = edge.unwrap_or(v.pos + f * 0.55 + Vec3::Y) + f * 0.05;
        }
        let mine = if Some(c.id) == s.id { s.me.and_then(|m| m.vault) } else { None };
        c.climb = mine.map_or((c.climb + dt / 0.80).min(1.0), |m| m.t);
        c.vault = ease(c.vault, on(F_VAULT), if on(F_VAULT) > 0.0 { 22.0 } else { 12.0 });
        if c.vault < 0.02 { c.vault = 0.0 }
        // granada: pagbaba ng kamay = pagbitaw
        if v.flags & F_COOK != 0 { c.wind = (c.wind + dt / WINDUP).min(1.0) } else if c.wind > 0.0 {
            if c.wind > 0.45 { c.toss = 0.0 }
            c.wind = 0.0;
        }
        c.toss = (c.toss + dt / 0.52).min(1.0);
        c.aim = ease(c.aim, on(F_AIM), if on(F_AIM) > 0.0 { 13.0 } else { 6.0 });
        c.sprint = ease(c.sprint, on(F_SPRINT) * (1.0 - on(F_AIM)), 9.0);
        c.kick *= (-14.0 * dt).exp();
        c.chute = (c.chute + dt * 0.95).min(1.0);
        c.healt = (c.healt + dt / 3.0).min(1.0);
        c.reload = if v.flags & F_RELOAD != 0 { c.reload + dt / v.weapon.stats().reload.max(0.5) } else { 0.0 };
        let air = v.flags & F_AIR != 0 && act == Act::Walk && car.is_none();
        // ---- mga naiiwan sa galaw
        let g = &mut c.galaw;
        let raw = (flat - g.vel) / dt;
        g.vel = flat;
        g.acc += (raw.clamp_length_max(45.0) - g.acc) * (1.0 - (-9.0 * dt).exp());
        if air {
            g.fell = if g.air { g.fell.min(c.vel.y) } else { c.vel.y.min(0.0) };
        } else if g.air && act == Act::Walk && car.is_none() && c.vault == 0.0 {
            g.land = (g.fell.abs() / 9.5).clamp(0.25, 1.0);
        }
        g.air = air;
        g.land = (g.land - dt * 2.7).max(0.0);
        let plant = alive && !air && act == Act::Walk && car.is_none() && c.prone < 0.3 && c.vault == 0.0 && speed < 0.35;
        let mut lift = 0.0;
        if !plant || !g.paa.is_finite() {
            (g.paa, g.turn) = (v.yaw, None);
        } else if let Some((from, to, t)) = g.turn {
            let t = t + dt / 0.34;
            let k = smooth(t);
            g.paa = from + balik(to - from) * k;
            // unang humahakbang ang paa sa panig ng liko
            let s = if balik(to - from) < 0.0 { 1.0 } else { -1.0 };
            lift = (t * std::f32::consts::TAU).sin() * s;
            g.turn = (t < 1.0).then_some((from, to, t));
        } else if balik(v.yaw - g.paa).abs() > 0.72 {
            g.turn = Some((g.paa, v.yaw + balik(v.yaw - g.paa) * 0.12, 0.0));
        }
        let iwan = if plant { balik(g.paa - v.yaw).clamp(-1.1, 1.1) } else { 0.0 };
        let land = if act == Act::Chute { 1.0 - ((v.pos.y - w.floor(v.pos, 0.1, v.pos.y + 0.3) - 1.2) / 4.0).clamp(0.0, 1.0) } else { smooth(g.land) };
        let acc = t.rotation.inverse() * g.acc;
        let acc = Vec2::new(acc.x, -acc.z);
        if alive && !air && act == Act::Walk && car.is_none() && c.vault == 0.0 && c.prone < 0.5 {
            c.step += speed * dt;
            if c.step > 2.1 {
                c.step = 0.0;
                if speed > RUN * 0.6 && far < 45.0 && Some(c.id) != s.id {
                    sfx.step(Some(v.pos), if v.flags & F_SPRINT != 0 { 0.8 } else { 0.6 }, w.surface_under(v.pos));
                }
            }
        }
        equip(&mut commands, &lib, &kits, root, c, v.weapon, v.gear, act == Act::Chute, alive && v.flags & F_HEAL != 0, matches!(act, Act::Fall | Act::Chute));
        // malalayo: kalahati lang ng frames
        if far > 90.0 && (frame.0 + c.id as u32) % 2 == 0 {
            c.muzzle = t.transform_point(c.dulo);
            continue;
        }
        let inv = t.rotation.inverse() * flat;
        let input = PoseIn {
            fwd: if car.is_some() { 0.0 } else { -inv.z }, side: ride.map_or(inv.x, |c| if gunner { 0.0 } else if c.1 >= HANG { (c.0.paint >= 4) as i32 as f32 } else { c.0.now.steer }), phase: c.phase, crouch: c.crouch, pitch: v.pitch, air, dead: if alive { 0.0 } else { (c.dead / 0.85).clamp(0.02, 1.0) }, way: c.id % 3, kick: c.kick, aim: c.aim, sprint: c.sprint,
            reload: if c.reload > 0.0 { c.reload.min(1.0) } else { -1.0 }, heal: v.flags & F_HEAL != 0, help: v.flags & F_HELP != 0, vy: c.vel.y, land, acc, iwan, hakbang: lift, buka: c.chute, down: v.flags & F_DOWN != 0, lean: car.map_or(0.0, |c| if c.0.kind.bike() { c.0.roll } else { 0.0 }), act, prone: c.prone, vault: c.vault, climb: c.climb, ledge: t.rotation.inverse() * (c.ledge - t.translation), wind: c.wind, toss: c.toss, ride: car.filter(|_| !gunner).map(|(n, k)| (n.kind, k, turn)), time: time.elapsed_secs() + c.id as f32 * 1.7, weapon: v.weapon,
        };
        let (at, rot) = (t.translation, t.rotation);
        let near = far < 30.0 && car.is_none();
        let ground = |x: f32, z: f32| {
            if !near {
                return 0.0;
            }
            let p = at + rot * Vec3::new(x, 0.0, z);
            (w.floor(p, 0.04, at.y + 0.42) - at.y).clamp(-0.40, 0.42)
        };
        // naubos na ang ibinabato: tapusin muna ang hagis bago ang susunod na hawak
        let shown = if c.toss < 0.8 && !v.weapon.throwable() { WeaponId::Frag } else { v.weapon };
        let (pose, mut gun, _) = solve(&c.bones.as_ref().unwrap().rest, &grips.get(c.look, shown), &PoseIn { weapon: shown, ..input }, &ground);
        if shown != v.weapon {
            gun.scale = Vec3::splat(0.0001);
        }
        // kakamatay lang: mula sa mismong tindig na ito ang simula ng bagsak
        if !alive && c.dead < 0.4 && act == Act::Walk && far < 130.0 && soft < 14 {
            let (pose, gun, _) = solve(&c.bones.as_ref().unwrap().rest, &grips.get(c.look, v.weapon), &PoseIn { dead: 0.0, ..input }, &ground);
            let world: rig::Joints = std::array::from_fn(|b| (t.transform_point(pose[b].0), t.rotation * pose[b].1));
            let mut r = Rag::new(world, *t * Transform { scale: Vec3::ONE, ..gun }, c.vel.clamp_length_max(18.0), t.rotation * Vec3::NEG_Z);
            for b in &falls.blasts {
                r.blast(b);
            }
            if let Some((h, _)) = falls.hits.get(&c.id) {
                r.hit(*h);
            }
            soft += 1;
            c.rag = Some(Box::new(r));
        }
        // biglang palit ng tindig (talon, lapag, sakay, gamot, armas): haluin sa halip na tumalon
        let mut pose = pose;
        let g = &mut c.galaw;
        let mode = act as u8 | (air as u8) << 2 | (car.is_some() as u8) << 3 | ((v.flags & F_HEAL != 0) as u8) << 4 | ((v.flags & F_HELP != 0) as u8) << 5 | ((v.flags & F_DOWN != 0) as u8) << 6;
        let key = (mode, car.map_or(0, |c| c.1 + 1), shown, input.fwd < -0.30 * speed.max(0.3));
        if key != g.key {
            g.from = g.last.filter(|_| alive);
            (g.key, g.halo) = (key, 0.0);
        }
        if g.from.is_some() {
            g.halo += dt / if act == Act::Chute || act == Act::Fall { 0.55 } else { 0.20 };
            if g.halo >= 1.0 {
                g.from = None;
            }
        }
        if let Some((p, q)) = &g.from {
            let k = smooth(g.halo);
            let scale = gun.scale;
            (pose, gun, _) = rig::blend((*p, *q, Vec3::ZERO), (pose, gun, Vec3::ZERO), k);
            gun.scale = scale;
        }
        g.last = Some((pose, gun));
        put(c, &pose, gun, &mut nodes);
        c.head = t.transform_point(pose[rig::HEAD].0 + Vec3::Y * 0.36);
        c.dulo = gun.transform_point(marks(v.weapon).muzzle);
        c.muzzle = t.transform_point(c.dulo);
    }
}

/// 3rd person: sipa ng sariling baril, dulo nito, at itago kapag nasa unang-taong view na ang camera.
pub fn own(mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, mut feel: ResMut<Feel>, mut q: Query<(&mut Soldier, &mut Visibility)>) {
    let fired = msgs.read().filter(|m| matches!(m, GameMsg::Sim(SimEvent::Fire { pellet: 0, .. }))).count() > 0;
    let Some(s) = session else { return };
    let on_foot = s.me.is_some_and(|m| matches!(m.mode, Mode::Walk) || m.mode == Mode::Ride && m.car.is_none());
    for (mut c, mut v) in q.iter_mut().filter(|c| Some(c.0.id) == s.id) {
        if !on_foot {
            continue;
        }
        // piloto ng drone: makikita ng sariling drone ang katawan
        if s.me.is_some_and(|m| m.drone.is_some_and(|d| d.t > SUOT)) {
            v.set_if_neq(Visibility::Inherited);
            continue;
        }
        if feel.back < 0.35 || feel.tight {
            v.set_if_neq(Visibility::Hidden);
            continue;
        }
        if fired {
            c.kick = 1.0;
        }
        feel.muzzle_world = c.muzzle;
    }
}

/// Anino sa paa para nakadikit sa lupa ang itsura sa Low.
pub fn blobs(mut commands: Commands, q: Query<Entity, Added<Soldier>>, set: Res<crate::settings::Settings>, lib: Res<Library>, mut meshes: ResMut<Assets<Mesh>>, mut mesh: Local<Option<Handle<Mesh>>>) {
    if set.quality != crate::settings::Quality::Low {
        return;
    }
    let h = mesh.get_or_insert_with(|| meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(0.5)))).clone();
    for e in &q {
        commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(lib.blob.clone()), NotShadowCaster, Transform::from_xyz(0.0, 0.02, 0.0), ChildOf(e)));
    }
}

/// Putok, tama at pagsabog mula sa server.
pub fn events(mut recoil: ResMut<crate::yupi::Putok>, mut balas: ResMut<crate::lipad::Balas>, mut commands: Commands, snd: Res<crate::fx::Sounds>, mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, mut fx: Fx, mut sfx: Sfx, mut feel: ResMut<Feel>, mut q: Query<&mut Soldier>) {
    let Some(s) = session else {
        msgs.clear();
        return;
    };
    for m in msgs.read() {
        let GameMsg::Net(m) = m else { continue };
        match m {
            ServerMsg::Shot { id, weapon, origin, dir, flesh } => {
                let mut from = *origin;
                if let Some(mut c) = q.iter_mut().find(|c| c.id == *id) {
                    c.kick = 1.0;
                    from = c.muzzle;
                }
                if weapon.melee() {
                    sfx.play("swing", 0.7, Some(*origin));
                    if *flesh {
                        fx.blood(*origin + *dir * 1.4, *dir);
                    }
                    continue;
                }
                sfx.shot(*weapon, *origin);
                if matches!(weapon, WeaponId::Mortar | WeaponId::Kanyon) {
                    from = *origin;
                }
                if *weapon == WeaponId::Kanyon {
                    fx.cannon(from, *dir, s.world.height(from.x, from.z));
                    recoil.0.push(from);
                }
                fx.flash_world(*weapon, from, *dir);
                if *weapon == WeaponId::Rpg {
                    fx.backblast(from - *dir * 1.25, -*dir);
                }
                let car = s.remotes.get(id).and_then(|r| r.now).and_then(|v| v.seat).map(|x| x.car);
                balas.fire(*id, *weapon, *origin, *dir, from, car, false);
            }
            ServerMsg::Boom { pos, size } => {
                fx.boom(*pos, *size, s.world.floor(*pos, 0.1, pos.y + 0.2));
            }
            ServerMsg::Smoke { pos } => {
                fx.smoke_cloud(*pos);
                sfx.play("hiss", 0.9, Some(*pos));
            }
            ServerMsg::Fire { pos } => {
                fx.burst(*pos);
                sfx.far("basag", 1.0, *pos, 22.0);
                crate::fx::start_fire(&mut commands, &snd, 0.0, *pos);
            }
            ServerMsg::Hurt { damage, from } => {
                sfx.play(if from.is_some() { "hurt" } else { "zone" }, 0.6, None);
                feel.shake = feel.shake.max((*damage as f32 / 120.0).min(0.6));
            }
            ServerMsg::Hit { part, killed, .. } => {
                sfx.play(if *part == Part::Head { "headshot" } else { "hit" }, 0.6, None);
                if *killed {
                    sfx.play("kill", 0.5, None);
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- mga gamit sa lupa

#[derive(Component)]
pub struct Drop(pub u16);
fn loot_model(i: Item) -> (String, Quat, f32) {
    let flat = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    match i {
        Item::Gun(w) => (format!("{}_lo", w.stats().file), if w.class() == 4 { Quat::IDENTITY } else { flat }, if w.class() == 4 { 0.05 } else if w.stats().blast.is_some() { 0.055 } else { 0.035 }),
        Item::Ammo(Ammo::Rocket) => ("rocket".into(), Quat::from_rotation_z(0.5), 0.045),
        Item::Ammo(Ammo::A81) => ("bala81".into(), Quat::from_rotation_z(0.3), 0.042),
        Item::Ammo(a) => (format!("l_ammo{}", a as u8), Quat::IDENTITY, 0.0),
        Item::Vest(l) => (format!("vest{l}_tupi"), Quat::IDENTITY, 0.0),
        Item::Helmet(l) => (format!("helmet{l}_lakan"), Quat::from_rotation_x(0.12), -0.055),
        Item::Bandage => ("l_bandage".into(), Quat::IDENTITY, 0.0),
        Item::Medkit => ("l_medkit".into(), Quat::from_rotation_x(-1.5708), 0.055),
        Item::Frag => ("frag_lo".into(), Quat::from_rotation_z(1.4), 0.032),
        Item::Molotov => ("molotov_lo".into(), Quat::from_rotation_z(1.5708), 0.032),
        // nakahiga, nakaharap sa langit ang timer
        Item::C4 => ("c4_lo".into(), Quat::from_rotation_x(-1.5708), 0.018),
        Item::Trip => ("trip_lo".into(), Quat::IDENTITY, 0.047),
        Item::Drone => ("drone".into(), Quat::IDENTITY, 0.085),
        Item::Smoke => ("smoke_lo".into(), Quat::from_rotation_z(1.5708), 0.032),
    }
}
pub fn loot(mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, kits: Res<Kits>, isla: Res<Isla>, q: Query<(Entity, &Drop)>, mut rev: Local<u32>, set: Res<crate::settings::Settings>) {
    let Some(s) = session else {
        for (e, _) in &q {
            commands.entity(e).despawn();
        }
        *rev = 0;
        return;
    };
    if s.loot_rev == *rev || !kits.ready() {
        return;
    }
    *rev = s.loot_rev;
    let mut have = std::collections::HashSet::new();
    for (e, d) in &q {
        if s.loot.contains_key(&d.0) {
            have.insert(d.0);
        } else {
            commands.entity(e).despawn();
        }
    }
    let k = match set.quality {
        crate::settings::Quality::Low => 0.7,
        _ => 1.0,
    };
    for l in s.loot.values().filter(|l| !have.contains(&l.id)) {
        let (name, rot, up) = loot_model(l.item);
        let p = unpack_pos(l.pos);
        let yaw = Quat::from_rotation_y((l.id as f32 * 2.399) % std::f32::consts::TAU);
        let n = if p.y < isla.0.height(p.x, p.z) + 0.12 { isla.0.normal(p.x, p.z) } else { Vec3::Y };
        let t = Transform { translation: p + n * up, rotation: Quat::from_rotation_arc(Vec3::Y, n) * yaw * rot, scale: Vec3::splat(if matches!(l.item, Item::Gun(_)) { 1.0 } else { 1.08 }) };
        let e = commands.spawn((Drop(l.id), t, Visibility::Inherited)).id();
        if let Some(kit) = kits.all.get(&name) {
            let r = match l.item { Item::Gun(_) | Item::Vest(_) => 70.0, _ => 48.0 } * k;
            for (m, mat) in &kit.lod[0] {
                commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(lib.tinted(mat, 0)), Transform::default(), ChildOf(e), VisibilityRange { start_margin: 0.0..0.0, end_margin: r..r * 1.1, use_aabb: false }));
            }
        }
    }
}
/// Gamit na tinitingnan o pinakamalapit sa paa; ito ang kukunin ng F.
pub fn looked_at(s: &Session, wish: &Wish) -> Option<Loot> {
    let me = s.me.filter(|m| m.mode == Mode::Walk && !m.down)?;
    let eye = me.eye();
    let dir = look_dir(wish.yaw, wish.pitch);
    s.loot.values().filter_map(|l| {
        let p = unpack_pos(l.pos);
        let d = p + Vec3::Y * 0.08 - eye;
        let len = d.length();
        if p.distance(me.pos + Vec3::Y * 0.6) > 2.5 {
            return None;
        }
        let aim = d.normalize().dot(dir);
        let flat = Vec2::new(d.x, d.z).length();
        // sa paanan (hindi tinututukan): huwag baril na papalit sa hawak
        if aim <= 0.93 && matches!(l.item, Item::Gun(_)) && me.slots[0].is_some() && me.slots[1].is_some() {
            return None;
        }
        let k = if aim > 0.93 { 10.0 + aim * 20.0 - len * 0.3 } else if flat < 1.15 { 3.0 - flat } else { return None };
        s.world.line_of_sight(eye, p + Vec3::Y * 0.12).then_some((k, *l))
    }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}

// ---------------------------------------------------------------- mga modelo sa menu at larawan

/// Nakatayong modelo: pose, vest at helmet.
#[derive(Component)]
pub struct Dummy(pub PoseIn, pub u8);
/// Para sa larawan: ragdoll na ganito na katagal mula sa sabog sa puntong ito.
#[derive(Component)]
pub struct Tapon(pub f32, pub Vec3);
pub fn dummies(mut commands: Commands, lib: Res<Library>, kits: Res<Kits>, grips: Res<Grips>, isla: Res<Isla>, time: Res<Time>, squad: Query<(), With<Squad>>, mut q: Query<(Entity, &mut Soldier, &Dummy, &mut Visibility, &mut Transform, Option<&Tapon>)>, mut nodes: Query<&mut Transform, Without<Soldier>>) {
    for (root, mut c, d, mut vis, mut t, tapon) in &mut q {
        if c.bones.is_none() || !kits.ready() {
            continue;
        }
        let c = &mut *c;
        vis.set_if_neq(Visibility::Inherited);
        c.chute = 1.0;
        equip(&mut commands, &lib, &kits, root, c, d.0.weapon, d.1, d.0.act == Act::Chute, d.0.heal, matches!(d.0.act, Act::Fall | Act::Chute));
        c.healt = 0.7;
        c.ihip = if d.0.act == Act::Fall { Vec3::Y * 9.0 } else if d.0.act == Act::Chute { Vec3::Y * 3.0 } else { t.rotation * Vec3::new(-d.0.side, 0.0, d.0.fwd).clamp_length_max(8.0) };
        let live = squad.contains(root);
        let p = PoseIn { time: if live { time.elapsed_secs() + c.id as f32 * 1.9 } else { d.0.time }, ..d.0 };
        let (at, rot) = (t.translation, t.rotation);
        let ground = |x: f32, z: f32| {
            if p.weapon == WeaponId::Kal50 {
                return 0.0;
            }
            let p = at + rot * Vec3::new(x, 0.0, z);
            (isla.0.floor(p, 0.04, at.y + 0.42) - at.y).clamp(-0.4, 0.42)
        };
        let (pose, gun, _) = solve(&c.bones.as_ref().unwrap().rest, &grips.get(c.look, p.weapon), &p, &ground);
        if let Some(x) = tapon {
            if c.rag.is_none() {
                let world: rig::Joints = std::array::from_fn(|b| (t.transform_point(pose[b].0), t.rotation * pose[b].1));
                let mut r = Rag::new(world, *t * gun, Vec3::ZERO, t.rotation * Vec3::NEG_Z);
                r.blast(&crate::lambot::Sabog { at: x.1, size: 1.0, age: 0.0 });
                for _ in 0..(x.0 * 60.0) as i32 {
                    r.step(1.0 / 60.0, &isla.0, &[]);
                }
                c.rag = Some(Box::new(r));
            }
            let r = c.rag.as_ref().unwrap();
            let (pose, gun) = r.pose();
            *t = Transform::from_translation(r.root());
            put(c, &pose, gun, &mut nodes);
            continue;
        }
        put(c, &pose, gun, &mut nodes);
    }
}

/// Mga tauhan sa menu: ang napili sa harap, dalawang kasama sa likod.
#[derive(Component)]
pub struct Squad;
/// Kinatatayuan sa menu: gitna at direksyon ng tingin ng camera.
pub const STAGE: (Vec3, f32) = (Vec3::new(-452.0, 0.0, 688.0), 1.35);
pub fn squad(mut commands: Commands, lib: Res<Library>, kits: Res<Kits>, isla: Res<Isla>, set: Res<crate::settings::Settings>, session: Option<Res<Session>>, photo: Option<Res<crate::demo::Photo>>, q: Query<Entity, With<Squad>>, mut shown: Local<Option<u8>>) {
    if session.is_some() || photo.is_some() {
        for e in &q {
            commands.entity(e).despawn();
        }
        *shown = None;
        return;
    }
    if !kits.ready() || *shown == Some(set.look) {
        return;
    }
    for e in &q {
        commands.entity(e).despawn();
    }
    *shown = Some(set.look);
    let n = LOOKS.len() as u8;
    let r = Quat::from_rotation_y(STAGE.1);
    let b = PoseIn::default();
    for (i, (look, off, yaw, gear, p)) in [
        (set.look, Vec3::new(0.0, 0.0, 0.0), 0.35, 0, PoseIn { weapon: WeaponId::Ar4, ..b }),
        ((set.look + 5) % n, Vec3::new(-1.35, 0.0, 1.25), 0.05, 0b0101, PoseIn { weapon: WeaponId::K30, ..b }),
        ((set.look + 2) % n, Vec3::new(1.30, 0.0, 1.10), 0.65, 0b1010, PoseIn { weapon: WeaponId::Sm9, ..b }),
    ].into_iter().enumerate() {
        let at = STAGE.0 + r * off;
        let at = at.with_y(isla.0.height(at.x, at.z));
        let e = spawn_soldier(&mut commands, &lib, 240 + i as u8, look, at);
        commands.entity(e).insert((Squad, Dummy(p, gear), Transform::from_translation(at).with_rotation(r * Quat::from_rotation_y(yaw - 0.3))));
    }
}
