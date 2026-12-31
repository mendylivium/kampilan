//! Mga jeepney at tricycle sa screen: katawan, gulong, usok, tunog ng makina, preno at busina.
use crate::assets::Library;
use crate::fx::{Fx, Sfx, Sounds};
use crate::isla::Kits;
use crate::session::{GameMsg, Session, Wish};
use crate::settings::Settings;
use crate::view::MainCam;
use bevy::audio::Volume;
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::net::*;
use shared::*;
use std::collections::HashMap;

#[derive(Component)]
pub struct CarBody {
    id: u8,
    kind: Ride,
    paint: u8,
    wheels: Vec<(Entity, usize)>,
    salamin: Vec<Entity>,
    skin: Vec<Entity>,
    burnt: bool,
    /// Bukas ang ilaw: may nagmamaneho.
    lit: bool,
    roll: f32,
    steer: f32,
    smoke: f32,
    dead: f32,
    /// Segundo pang bubuga ng maitim na usok ang tambutso, at hanggang sa susunod na buga.
    pub soot: f32,
    puff: f32,
    pub hurt: crate::yupi::Yupi,
    /// Turret at kanyon ng tanke; katawan, bisig, siko at pala ng backhoe; talim ng bulldozer (`kanyon`).
    top: [Option<Entity>; 4],
    /// Mga ngipin ng uod: (piraso, panig, puwesto sa hanay), at nalakbay ng kaliwa at kanan.
    links: Vec<(Entity, usize, usize)>,
    rolled: [f32; 2],
    last_yaw: f32,
    /// Machine gun sa taas ng tanke kapag walang gunner.
    mg: Option<Entity>,
    /// Kakabagsak lang ng pala.
    pub dug: bool,
    /// Segundo mula nang pumutok ang kanyon.
    pub recoil: f32,
    /// Uga ng katawan sa suspension: angat ng harap at hilig sa gilid (radians), at ang bilis nito.
    rock: Vec2,
    pub rock_v: Vec2,
}
impl CarBody {
    pub fn info(&self) -> (u8, Ride) {
        (self.id, self.kind)
    }
    pub fn wheels(&self) -> &[(Entity, usize)] {
        &self.wheels
    }
    pub fn tops(&self) -> [Option<Entity>; 4] {
        self.top
    }
    pub fn skin(&self) -> &[Entity] {
        &self.skin
    }
}

#[derive(Resource)]
pub struct CarScenes(HashMap<&'static str, Handle<WorldAsset>>);
pub fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(CarScenes(["jeep", "jeepb", "trike", "motor", "scoot", "ebike", "tank", "hukay", "dozer", "pickup", "trak"].into_iter().map(|f| (f, server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{f}.glb"))))).collect()));
}
pub fn spawn_car(commands: &mut Commands, scenes: &CarScenes, id: u8, kind: Ride, paint: u8, at: Transform) -> Entity {
    commands.spawn((CarBody { id, kind, paint, wheels: vec![], skin: vec![], salamin: vec![], burnt: false, lit: false, roll: 0.0, steer: 0.0, smoke: 0.0, dead: 0.0, soot: 0.0, puff: 0.0, hurt: default(), dug: false, top: [None; 4], links: vec![], rolled: [0.0; 2], last_yaw: 0.0, mg: None, rock: Vec2::ZERO, rock_v: Vec2::ZERO, recoil: 9.0 }, WorldAssetRoot(scenes.0[crate::assets::body(kind, paint).0].clone()), at, Visibility::Inherited)).id()
}

pub fn sync(mut commands: Commands, session: Option<Res<Session>>, scenes: Res<CarScenes>, kits: Res<Kits>, q: Query<(Entity, &CarBody), (Without<Parade>, Without<Hulog>)>) {
    let mut have = HashMap::new();
    for (e, c) in &q {
        let ok = session.as_ref().and_then(|s| s.cars.get(&c.id)).is_some_and(|n| n.now.kind == c.kind && n.paint == c.paint);
        if ok { have.insert(c.id, ()); } else { commands.entity(e).despawn() }
    }
    let Some(s) = session else { return };
    if !kits.ready() {
        return;
    }
    for (id, c) in s.cars.iter().filter(|c| !have.contains_key(c.0)).take(3) {
        spawn_car(&mut commands, &scenes, *id, c.now.kind, c.paint, Transform::from_translation(c.now.pos).with_rotation(c.now.rot()));
    }
}

/// Mga gumagalaw na bahagi na may sariling node.
const TAAS: [&str; 4] = ["tore", "kanyon", "siko", "pala"];
/// Landas ng uod ng tanke, backhoe at bulldozer (galing sa tools/sasakyan/hugis.py), hinati sa magkakapantay na pagitan.
pub struct Uod {
    /// Layo ng gitna ng uod mula sa gitna ng sasakyan.
    x: f32,
    /// Agwat ng mga ngipin, at ilan bawat panig.
    pub gap: f32,
    pub n: usize,
    /// (pasulong, pataas) sa bawat dulo ng hati, at haba mula sa simula.
    pts: Vec<(Vec2, f32)>,
}
impl Uod {
    pub fn of(kind: Ride) -> Option<&'static Uod> {
        static U: std::sync::OnceLock<HashMap<&'static str, Uod>> = std::sync::OnceLock::new();
        #[derive(serde::Deserialize)]
        struct Raw {
            x: f32,
            pts: Vec<[f32; 2]>,
        }
        let u = U.get_or_init(|| {
            let raw: HashMap<String, Raw> = serde_json::from_str(include_str!("../../../assets/uod.json")).expect("uod.json");
            raw.into_iter().filter_map(|(k, r)| {
                let k = ["tank", "hukay", "dozer"].into_iter().find(|n| *n == k)?;
                let (mut pts, mut far) = (vec![], 0.0);
                for i in 0..=r.pts.len() {
                    let p = Vec2::from(r.pts[i % r.pts.len()]);
                    if let Some((q, _)) = pts.last() { far += p.distance(*q) }
                    pts.push((p, far));
                }
                let n = (far / 0.195).round() as usize;
                Some((k, Uod { x: r.x, gap: far / n as f32, n, pts }))
            }).collect()
        });
        u.get(kind.stats().file)
    }
    /// Lagay ng ngipin sa layong `s` sa landas; `side` = 1 kanan, -1 kaliwa.
    pub fn at(&self, s: f32, side: f32) -> Transform {
        let all = self.gap * self.n as f32;
        let s = s.rem_euclid(all);
        let i = self.pts.partition_point(|p| p.1 <= s).clamp(1, self.pts.len() - 1);
        let ((a, sa), (b, sb)) = (self.pts[i - 1], self.pts[i]);
        let p = a.lerp(b, (s - sa) / (sb - sa).max(1e-5));
        // makinis na ikot sa mga dulo: halo ng direksyon ng magkatabing hati
        let d = |k: usize| { let m = self.pts.len() - 1; (self.pts[k % m + 1].0 - self.pts[k % m].0).normalize_or_zero() };
        let f = (s - sa) / (sb - sa).max(1e-5);
        let here = d(i - 1);
        let near = if f < 0.5 { d(i + self.pts.len() - 3) } else { d(i) };
        let d = here.lerp(near, (f - 0.5).abs()).normalize_or(here);
        Transform::from_translation(Vec3::new(self.x * side, p.y, -p.x)).with_rotation(Quat::from_rotation_x(d.y.atan2(d.x)))
    }
}

/// Hanapin ang mga gulong at lagyan ng tamang pintura.
pub fn index(mut commands: Commands, mut q: Query<(Entity, &mut CarBody, Has<Parade>)>, kids: Query<&Children>, names: Query<&Name>, up: Query<&ChildOf>, mats: Query<&GltfMaterialName>, lib: Res<Library>, kits: Res<Kits>, shapes: Query<&Mesh3d>) {
    for (root, mut c, show) in &mut q {
        if c.kind == Ride::Tank && c.mg.is_none() && kits.ready() {
            let e = commands.spawn((Transform::from_xyz(0.0, -9.0, 0.0), Visibility::Inherited, ChildOf(root))).id();
            crate::isla::spawn_parts(&mut commands, &lib, &kits, "kal50_lo", e, 0);
            c.mg = Some(e);
        }
        if !c.skin.is_empty() {
            continue;
        }
        c.lit |= show;
        let mut found = vec![];
        let mut link = None;
        for d in kids.iter_descendants(root) {
            if let Ok(n) = names.get(d) && let Some(k) = n.strip_prefix('g').and_then(|k| k.parse::<usize>().ok()) && !mats.contains(d) {
                c.wheels.push((d, k));
            }
            if let Ok(n) = names.get(d) && !mats.contains(d) && let Some(k) = TAAS.iter().position(|x| *x == n.as_str()) {
                c.top[k] = Some(d);
            }
            // ngipin ng uod: huwarang piraso na pararamihin sa buong landas
            if mats.contains(d) && std::iter::once(d).chain(up.iter_ancestors(d)).filter_map(|e| names.get(e).ok()).any(|n| n.as_str() == "kabit") {
                commands.entity(d).insert(Visibility::Hidden);
                link = shapes.get(d).ok().map(|m| m.0.clone());
                continue;
            }
            if mats.contains(d) {
                let topside = std::iter::once(d).chain(up.iter_ancestors(d)).filter_map(|e| names.get(e).ok()).any(|n| TAAS.contains(&n.as_str()));
                let far = std::iter::once(d).chain(up.iter_ancestors(d)).filter_map(|e| names.get(e).ok()).any(|n| n.starts_with("malayo"));
                let r = if topside { VisibilityRange { start_margin: 0.0..0.0, end_margin: 700.0..700.0, use_aabb: false } } else if far { VisibilityRange { start_margin: 55.0..55.0, end_margin: 700.0..700.0, use_aabb: false } } else { VisibilityRange { start_margin: 0.0..0.0, end_margin: 55.0..55.0, use_aabb: false } };
                if mats.get(d).is_ok_and(|m| m.0 == "glass") {
                    // malinaw na salamin; nawawala kapag sumabog
                    commands.entity(d).insert((r, NotShadowCaster));
                    c.salamin.push(d);
                    continue;
                }
                commands.entity(d).insert((r, MeshMaterial3d(lib.car(c.kind, c.paint, false, c.lit))));
                found.push(d);
            }
        }
        c.wheels.sort_by_key(|w| w.1);
        c.wheels.dedup_by_key(|w| w.1);
        if let (Some(m), Some(u)) = (link, Uod::of(c.kind)) {
            for side in 0..2 {
                for k in 0..u.n {
                    let t = u.at(k as f32 * u.gap, side as f32 * 2.0 - 1.0);
                    let e = commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(lib.car(c.kind, c.paint, false, c.lit)), VisibilityRange { start_margin: 0.0..0.0, end_margin: 75.0..75.0, use_aabb: false }, t, ChildOf(root))).id();
                    c.links.push((e, side, k));
                    found.push(e);
                }
            }
        }
        c.skin = found;
    }
}

/// Lagay ng katawan, bisig, siko at pala ng backhoe.
fn braso(top: &[Option<Entity>; 4], car: &Car) -> Vec<(Entity, Vec3, Quat)> {
    let turn = Quat::from_rotation_y(car.turret);
    let (at, bend) = (car.joints(), car.arm());
    top.iter().enumerate().filter_map(|(k, e)| e.map(|e| if k == 0 { (e, Vec3::new(HUKAY.x, HUKAY.y, -HUKAY.z), turn) } else { (e, at[k - 1], turn * Quat::from_rotation_x(bend[k - 1])) })).collect()
}
/// Pihit ng gunner mula sa turret sa mga larawan.
pub const TUTOK_MG: f32 = 0.30;
/// Nakaposeng sasakyan sa mga larawan.
#[derive(Component)]
pub struct Tikas(pub Car);
pub fn tikas(q: Query<(&CarBody, &Tikas)>, mut nodes: Query<&mut Transform>) {
    for (c, k) in &q {
        let k0 = k.0;
        let base = Vec3::new(TORE.x, TORE.y, -TORE.z);
        let turn = Quat::from_rotation_y(k0.turret);
        let tank = |i: usize| c.top[i].map(|e| match i {
            0 => (e, base, turn),
            1 => (e, base + turn * Vec3::new(0.0, 0.0, -KANYON.0), turn * Quat::from_rotation_x(k0.gun)),
            _ => (e, base + turn * Vec3::new(0.40 - TORE.x, 2.34 - TORE.y, 0.22 + TORE.z), Quat::from_rotation_y(k0.turret + TUTOK_MG)),
        });
        let list = match k.0.kind { Ride::Tank => (0..3).filter_map(tank).collect(), Ride::Hukay => braso(&c.top, &k.0), Ride::Dozer => c.top[1].map(|e| (e, Vec3::new(0.0, TALIM.0, -TALIM.1), Quat::from_rotation_x(k.0.gun * TALIM.2))).into_iter().collect(), _ => vec![] };
        for (e, p, q) in list {
            if let Ok(mut t) = nodes.get_mut(e) {
                t.set_if_neq(Transform { translation: p, rotation: q, ..*t });
            }
        }
    }
}

pub fn animate(mut commands: Commands, session: Option<Res<Session>>, time: Res<Time>, lib: Res<Library>, mut q: Query<(&mut CarBody, &mut Transform)>, mut nodes: Query<&mut Transform, Without<CarBody>>, mut fx: Fx, cam: Query<&GlobalTransform, With<MainCam>>) {
    let Some(s) = session else { return };
    let dt = time.delta_secs();
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let driven: Vec<u8> = s.remotes.values().filter_map(|r| r.now).filter(|v| v.flags & F_ALIVE != 0).filter_map(|v| v.seat).chain(s.me.and_then(|m| m.seat)).filter(|x| x.seat == 0).map(|x| x.car).collect();
    let gunners: Vec<(u8, f32, f32)> = s.remotes.values().filter_map(|r| r.now).filter(|v| v.flags & F_ALIVE != 0).filter_map(|v| Some((v.seat.filter(|x| x.seat == GUNNER)?.car, v.yaw, v.pitch))).collect();
    for (mut c, mut t) in &mut q {
        let c = &mut *c;
        let Some(n) = s.cars.get(&c.id) else { continue };
        let st = c.kind.stats();
        let far = n.now.pos.distance(eye);
        let mut rot = n.now.rot();
        let mut pos = n.now.pos;
        if c.rock != Vec2::ZERO || c.rock_v != Vec2::ZERO {
            // malambot na suspension ng mabigat na sasakyan: mga isang uga bawat segundo, tatlo hanggang apat bago tumigil
            let mut left = dt.min(0.1);
            while left > 0.0 {
                let h = left.min(0.008);
                left -= h;
                let acc = -c.rock * 38.0 - c.rock_v * 3.2;
                c.rock_v += acc * h;
                c.rock += c.rock_v * h;
            }
            pos += rot * Vec3::new(-c.rock.y, 0.0, c.rock.x) * 1.6;
            rot *= Quat::from_euler(EulerRot::XYZ, c.rock.x, 0.0, c.rock.y);
            if c.rock.length() < 2e-4 && c.rock_v.length() < 2e-3 {
                (c.rock, c.rock_v) = (Vec2::ZERO, Vec2::ZERO);
            }
        }
        let next = c.hurt.hop(Transform::from_translation(pos).with_rotation(rot), c.kind);
        if c.kind == Ride::Hukay {
            // katawan, bisig, siko at pala; nakabagsak ang braso kapag wasak na
            let mut car = n.now;
            if n.hp == 0 {
                car.gun = -0.55;
            }
            for (e, p, q) in braso(&c.top, &car) {
                if let Ok(mut t) = nodes.get_mut(e) {
                    t.set_if_neq(Transform { translation: p, rotation: q, ..*t });
                }
            }
            if std::mem::take(&mut c.dug) && far < 160.0 {
                let p = n.now.scoop();
                let p = p.with_y(s.world.height(p.x, p.z).max(p.y - 0.4) + 0.1);
                for i in 0..9 {
                    let a = i as f32 * 2.4;
                    fx.soot(p + Vec3::new(a.cos(), 0.1, a.sin()) * 0.4, Vec3::new(a.cos() * 1.9, 1.5 + (a * 3.0).sin().abs(), a.sin() * 1.9), 0.35, 1.7, 1.1, Color::srgba(0.52, 0.43, 0.32, 0.45));
                }
            }
        } else if c.kind == Ride::Dozer {
            if let Some(e) = c.top[1] && let Ok(mut t) = nodes.get_mut(e) {
                let up = if n.hp == 0 { -0.04 } else { n.now.gun * TALIM.2 };
                t.set_if_neq(Transform { rotation: Quat::from_rotation_x(up), ..*t });
            }
        }
        if c.kind == Ride::Tank && let [Some(a), Some(b), ..] = c.top {
            // turret at kanyon; laylay kapag wasak na
            let dead = n.hp == 0;
            c.recoil += dt;
            let turn = Quat::from_rotation_y(n.now.turret) * if dead { Quat::from_euler(EulerRot::XYZ, 0.05, 0.0, 0.13) } else { Quat::IDENTITY };
            let base = Vec3::new(TORE.x, TORE.y - if dead { 0.05 } else { 0.0 }, -TORE.z);
            if let Ok(mut t) = nodes.get_mut(a) {
                t.set_if_neq(Transform { translation: base, rotation: turn, ..*t });
            }
            // braso at machine gun sa singsing ng hatch: sumusunod sa gunner, o nakapirme sa turret
            let man = gunners.iter().find(|g| g.0 == c.id);
            let own = s.me.is_some_and(|m| m.mount.is_some() && m.seat.is_some_and(|x| x.car == c.id)) && man.is_none();
            let (yaw, up) = man.map_or((n.now.turret, -0.05), |g| (g.1 - n.now.yaw, g.2));
            let ring = base + Quat::from_rotation_y(n.now.turret) * Vec3::new(0.40 - TORE.x, 2.34 - TORE.y, 0.22 + TORE.z);
            let face = Quat::from_rotation_y(yaw);
            let hide = |x: bool| if x { Vec3::splat(0.0001) } else { Vec3::ONE };
            if let Some(e) = c.top[2] && let Ok(mut t) = nodes.get_mut(e) {
                t.set_if_neq(Transform { translation: ring, rotation: face, scale: hide(dead || own) });
            }
            if let Some(e) = c.mg && let Ok(mut t) = nodes.get_mut(e) {
                let q = face * Quat::from_rotation_x(up);
                t.set_if_neq(Transform { translation: ring + face * Vec3::new(0.0, 0.295, -0.56) - q * Vec3::new(0.0, -0.122, -0.173), rotation: q, scale: hide(dead || own || man.is_some()) });
            }
            let up = Quat::from_rotation_x(if dead { -0.16 } else { n.now.gun });
            // 0.06 segundo paurong, tapos dahan-dahang itinutulak pabalik ng haydroliko
            let back = 0.52 * if c.recoil < 0.06 { (c.recoil / 0.06).sqrt() } else { let k = (1.0 - (c.recoil - 0.06) / 1.15).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) };
            if let Ok(mut t) = nodes.get_mut(b) {
                t.set_if_neq(Transform { translation: base + turn * (Vec3::new(0.0, 0.0, -KANYON.0) + up * Vec3::Z * back), rotation: turn * up, ..*t });
            }
        }
        if *t != next {
            *t = next;
        }
        let burnt = n.hp == 0;
        let lit = !burnt && driven.contains(&c.id);
        if (burnt, lit) != (c.burnt, c.lit) && !c.skin.is_empty() {
            (c.burnt, c.lit) = (burnt, lit);
            for e in &c.salamin {
                commands.entity(*e).insert(if burnt { Visibility::Hidden } else { Visibility::Inherited });
            }
            for e in &c.skin {
                commands.entity(*e).try_insert(MeshMaterial3d(if burnt { lib.materials["sunog_baga"].clone() } else { lib.car(c.kind, c.paint, burnt, lit) }));
            }
        }
        // uod: ang bawat panig ay may sariling bilis kapag lumiliko, kahit umiikot lang sa puwesto
        if let Some(u) = Uod::of(c.kind) {
            let turn = n.now.yaw - c.last_yaw;
            let turn = turn - (turn / std::f32::consts::TAU).round() * std::f32::consts::TAU;
            c.last_yaw = n.now.yaw;
            let turn = if turn.abs() < 0.3 && !burnt { turn } else { 0.0 };
            let go = if burnt { 0.0 } else { n.now.speed * dt };
            if far < 80.0 && (go != 0.0 || turn.abs() > 1e-5) {
                for (side, r) in c.rolled.iter_mut().enumerate() {
                    *r = (*r + go + turn * u.x * (side as f32 * 2.0 - 1.0)).rem_euclid(u.gap);
                }
                for (e, k) in &c.wheels {
                    let _ = k;
                    if let Ok(mut w) = nodes.get_mut(*e) {
                        let x = w.translation.x;
                        w.rotate_local_x(-(go + turn * x) / 0.34);
                    }
                }
                for (e, side, k) in &c.links {
                    if let Ok(mut t) = nodes.get_mut(*e) {
                        *t = u.at(*k as f32 * u.gap + c.rolled[*side], *side as f32 * 2.0 - 1.0);
                    }
                }
            }
        }
        // gulong
        if far < 90.0 && !c.kind.uod() && (n.now.speed != 0.0 || (n.now.steer - c.steer).abs() > 0.002) {
            c.roll = (c.roll - n.now.speed * dt / st.wheels[0].2).rem_euclid(std::f32::consts::TAU);
            c.steer += (n.now.steer - c.steer) * (1.0 - (-14.0 * dt).exp());
            for (e, k) in &c.wheels {
                if let Ok(mut w) = nodes.get_mut(*e) {
                    w.rotation = Quat::from_rotation_y(if *k >= st.steers { 0.0 } else if c.kind.bike() { c.steer * 0.3 } else { c.steer }) * Quat::from_rotation_x(c.roll);
                }
            }
        }
        // maitim na usok sa bawat bomba at arangkada
        if c.soot > 0.0 && far < 200.0 {
            c.soot -= dt;
            c.puff -= dt;
            // kasindami ang buga kahit mababa ang FPS
            let mut n_puffs = 0i32;
            while c.puff <= 0.0 && n_puffs < 5 {
                n_puffs += 1;
                c.puff += 0.045;
                blow(&mut fx, n.now.at(TAMBUTSO.x, TAMBUTSO.y, TAMBUTSO.z), n.now.rot() * Vec3::Z, n.now.vel(), n_puffs, time.elapsed_secs());
            }
        }
        // usok ng sira, apoy at alikabok
        if burnt && c.dead < 38.0 && c.dead + dt >= 38.0 {
            // patay na ang baga
            for e in &c.skin {
                commands.entity(*e).try_insert(MeshMaterial3d(lib.materials["sunog"].clone()));
            }
        }
        c.dead = if burnt { c.dead + dt } else { 0.0 };
        c.smoke -= dt;
        if c.smoke > 0.0 || far > 160.0 {
            continue;
        }
        let hood = match c.kind {
            Ride::Tank => n.now.at(0.0, 1.5, -2.0),
            Ride::Hukay => n.now.at(0.0, 2.0, -0.9),
            Ride::Dozer => n.now.at(0.0, 1.7, 1.0),
            Ride::Jeep => n.now.at(0.0, 1.0, 2.2),
            Ride::Trike => n.now.at(-0.3, 1.0, 0.2),
            Ride::Motor | Ride::Scoot => n.now.at(0.0, 0.6, 0.1),
            Ride::Ebike => n.now.at(0.0, 0.9, 0.9),
            Ride::Pickup => n.now.at(0.0, 1.1, 1.8),
            Ride::Trak => n.now.at(0.0, 0.9, 1.9),
        };
        let up = Vec3::Y * 1.6 + Vec3::new(0.35, 0.0, 0.15);
        if burnt && c.dead < 45.0 {
            // ang apoy ay sa sira.rs (`Siga`); dito ang mahabang haligi ng usok
            c.smoke = 0.15;
            let a = time.elapsed_secs() * 7.0;
            fx.soot(hood + Vec3::new(a.sin() * 0.5, 0.5, (a * 1.7).cos() * 0.5), up * 1.7, 0.55, 2.2, 3.4, Color::srgba(0.085, 0.08, 0.075, 0.30));
        } else if n.hp > 0 && n.hp <= 12 {
            c.smoke = 0.10;
            fx.soot(hood, up, 0.6, 1.3, 1.5, Color::srgba(0.07, 0.07, 0.07, 0.55));
            fx.soot(hood, up * 0.7, 0.45, 0.5, 0.35, Color::LinearRgba(LinearRgba::new(9.0, 3.4, 0.7, 0.8)));
        } else if n.hp > 0 && n.hp <= 40 {
            c.smoke = 0.22;
            fx.soot(hood, up * 0.8, 0.4, 1.0, 1.4, Color::srgba(0.62, 0.62, 0.60, 0.45));
        } else if n.now.speed.abs() > 5.0 && far < 90.0 {
            c.smoke = 0.09;
            let w = st.wheels[st.wheels.len() - 1];
            let p = n.now.at(w.0 * if (time.elapsed_secs() * 11.0).sin() > 0.0 { 1.0 } else { -1.0 }, 0.12, -w.1.abs() - 0.3);
            if !matches!(s.world.surface_under(p + Vec3::Y * 0.2), Surface::Concrete | Surface::Water) {
                fx.soot(p, Vec3::Y * 0.5 - n.now.vel() * 0.05, 0.5, 1.6, 1.0, Color::srgba(0.62, 0.52, 0.40, 0.22));
            }
        }
    }
}

pub struct Voices {
    engine: Entity,
    alarm: Option<Entity>,
    rev: f32,
    /// Tumutugtog na bomba o arangkada, at kung gaano pa ito katagal.
    shot: Option<(Entity, f32, bool)>,
    count: u32,
    /// Huling lagay ng braso o talim, at gaano kabigat ang trabaho ng haydroliko (0-1).
    gun: f32,
    work: f32,
    /// Motor ng turret ng tanke.
    turn: Option<Entity>,
    /// Gaano na katagal nakahinto; kailangan bago umarangkada ulit.
    still: f32,
}
impl Voices {
    fn end(self, commands: &mut Commands) {
        for e in [Some(self.engine), self.alarm, self.turn, self.shot.map(|s| s.0)].into_iter().flatten() {
            commands.entity(e).try_despawn();
        }
    }
}
/// Makina, tunog ng preno ng jeep (naka-loop habang nakapreno), at busina.
pub fn sounds(mut commands: Commands, session: Option<Res<Session>>, set: Res<Settings>, snd: Res<Sounds>, cam: Query<&GlobalTransform, With<MainCam>>, time: Res<Time>, mut live: Local<HashMap<u8, Voices>>, mut sinks: Query<(&mut SpatialAudioSink, &mut Transform)>, mut msgs: MessageReader<GameMsg>, mut sfx: Sfx, mut bodies: Query<&mut CarBody>) {
    let ear = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let Some(s) = session else {
        for (_, v) in live.drain() {
            v.end(&mut commands);
        }
        msgs.clear();
        return;
    };
    let mut revs = vec![];
    for m in msgs.read() {
        if let GameMsg::Net(ServerMsg::Rev { car }) = m {
            revs.push(*car);
        }
        if let GameMsg::Net(ServerMsg::Horn { car }) = m && let Some(c) = s.cars.get(car) {
            sfx.far(["busina_jeep", "busina_trike", "busina_motor", "busina_scoot", "busina_ebike", "busina_jeep", "busina_jeep", "busina_jeep", "busina_jeep", "busina_jeep"][c.now.kind as usize], 0.9, c.now.pos + Vec3::Y, 45.0);
        }
    }
    let dt = time.delta_secs();
    let mine = s.me.and_then(|m| m.seat).map(|x| x.car);
    let driver: Vec<u8> = s.remotes.values().filter_map(|r| r.now).filter(|v| v.flags & F_ALIVE != 0).filter_map(|v| v.seat).filter(|x| x.seat == 0).map(|x| x.car).collect();
    let near = |id: &u8| s.cars.get(id).filter(|c| c.hp > 0 && c.now.pos.distance(ear) < 130.0 && (driver.contains(id) || Some(*id) == mine));
    let gone: Vec<u8> = live.keys().filter(|id| near(id).is_none()).copied().collect();
    for id in gone {
        live.remove(&id).unwrap().end(&mut commands);
    }
    for id in s.cars.keys() {
        let Some(c) = near(id) else { continue };
        let jeep = c.now.kind == Ride::Jeep;
        let at = c.now.pos + Vec3::Y;
        let beside = ear + (at - ear).normalize_or(Vec3::Z);
        let looped = |v: f32| PlaybackSettings::LOOP.with_volume(Volume::Linear(v)).with_spatial(true).with_spatial_scale(bevy::audio::SpatialScale::new(1.0));
        let v = live.entry(*id).or_insert_with(|| Voices { engine: commands.spawn((AudioPlayer::new(snd.get(["makina_jeep", "makina_trike", "makina_motor", "makina_scoot", "makina_ebike", "makina_tank", "makina_tank", "makina_tank", "makina_jeep", "makina_jeep"][c.now.kind as usize])), looped(0.0), Transform::from_translation(beside))).id(), turn: None, alarm: None, rev: 0.0, shot: None, count: 0, gun: c.now.gun, work: 0.0, still: 1.0 });
        let d = at.distance(ear);
        let fall = |reach: f32| set.volume / (1.0 + (d / reach).powf(1.7));
        // apat na kambyo: tumataas ang ugong tapos bumababa sa bawat lipat
        let k = (c.now.speed.abs() / c.now.kind.stats().top).min(1.0);
        let g = [0.0, 0.16, 0.36, 0.64, 1.01];
        let n = (0..4).find(|i| k < g[i + 1]).unwrap_or(3);
        let rev = if c.now.speed.abs() < 0.3 { 0.0 } else { 0.25 + 0.75 * (k - g[n]) / (g[n + 1] - g[n]) * if n == 0 { 0.8 } else { 1.0 } };
        // walang kambyo ang scooter at ebike
        let rev = match c.now.kind { Ride::Scoot if rev > 0.0 => 0.38 + 0.62 * k.sqrt(), Ride::Ebike => k, Ride::Tank | Ride::Hukay | Ride::Dozer => 0.12 + 0.88 * k.max(c.now.steer.abs() * 0.8), _ => rev };
        if matches!(c.now.kind, Ride::Hukay | Ride::Dozer) {
            let busy = ((c.now.gun - v.gun).abs() / dt.max(0.004) * 0.5).min(1.0);
            v.work += (busy - v.work) * (1.0 - (-6.0 * dt).exp());
            if c.now.kind == Ride::Hukay && v.gun > -0.88 && c.now.gun <= -0.88 {
                sfx.far("kalampag", 1.0, c.now.scoop(), 60.0);
                if let Some(mut b) = bodies.iter_mut().find(|b| b.id == *id) {
                    b.dug = true;
                }
            }
            v.gun = c.now.gun;
        }
        if c.now.kind == Ride::Tank {
            // ugong ng motor ng turret, ayon sa bilis ng ikot
            let turn = c.now.turret - v.gun;
            let turn = turn - (turn / std::f32::consts::TAU).round() * std::f32::consts::TAU;
            v.gun = c.now.turret;
            v.work += ((turn.abs() / dt.max(0.004) / shared::sim::TURRET_V).min(1.0) - v.work) * (1.0 - (-7.0 * dt).exp());
            let e = *v.turn.get_or_insert_with(|| commands.spawn((AudioPlayer::new(snd.get("ikot_tore")), looped(0.0), Transform::from_translation(beside))).id());
            if let Ok((mut a, mut t)) = sinks.get_mut(e) {
                a.set_speed(0.70 + 0.40 * v.work);
                a.set_volume(Volume::Linear(0.60 * v.work * fall(13.0)));
                t.translation = beside;
            }
        }
        v.rev += (rev - v.rev) * (1.0 - (-7.0 * dt).exp());
        if let Ok((mut a, mut t)) = sinks.get_mut(v.engine) {
            a.set_speed(match c.now.kind {
                Ride::Jeep => 0.8 + 1.15 * v.rev,
                Ride::Trike => 0.85 + 2.0 * v.rev,
                Ride::Motor => 0.75 + 2.5 * v.rev,
                Ride::Scoot => 0.80 + 1.7 * v.rev,
                Ride::Ebike => 0.55 + 1.5 * v.rev,
                Ride::Pickup => 1.02 + 1.10 * v.rev,
                Ride::Trak => 0.70 + 0.95 * v.rev,
                Ride::Tank => 0.72 + 0.75 * v.rev,
                Ride::Hukay => 1.02 + 0.55 * v.rev.max(v.work),
                Ride::Dozer => 0.88 + 0.70 * v.rev.max(v.work),
            });
            // humihina ang loop habang tumutugtog ang totoong bomba o arangkada
            let duck = if v.shot.is_some() { 0.35 } else { 1.0 };
            // halos walang ingay ang de-kuryente
            let loud = if c.now.kind.uod() { 0.55 + 0.45 * v.rev } else if c.now.kind == Ride::Ebike { 0.02 + 0.34 * v.rev.min(0.6) } else { 0.30 + 0.45 * v.rev };
            a.set_volume(Volume::Linear(duck * loud * fall(if jeep { 16.0 } else if c.now.kind.uod() { 30.0 } else { 18.0 })));
            t.translation = beside;
        }
        // bomba at arangkada: totoong tunog ng jeep, may kasamang maitim na usok
        if jeep {
            let go = c.now.speed > 0.7 && v.still > 0.8 && !c.now.brake;
            v.still = if c.now.speed.abs() < 0.4 { v.still + dt } else { 0.0 };
            let pump = revs.contains(id);
            if go || pump && !v.shot.is_some_and(|s| s.2) {
                if let Some((e, ..)) = v.shot.take() {
                    commands.entity(e).try_despawn();
                }
                let (name, len) = if go { ("arangkada", 5.2) } else if v.count % 2 == 0 { ("bomba1", 1.2) } else { ("bomba2", 1.7) };
                v.count += !go as u32;
                v.shot = Some((commands.spawn((AudioPlayer::new(snd.get(name)), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(fall(26.0) / set.volume.max(0.01))).with_spatial(true).with_spatial_scale(bevy::audio::SpatialScale::new(1.0)), Transform::from_translation(beside))).id(), len, go));
                if let Some(mut b) = bodies.iter_mut().find(|b| b.id == *id) {
                    b.soot = if go { 1.6 } else { 0.55 };
                }
            }
            if let Some((e, left, run)) = &mut v.shot {
                *left -= dt;
                // binitawan o nagpreno: putulin ang arangkada
                let stop = *run && (c.now.brake || c.now.speed < 0.3);
                if let Ok((mut a, mut t)) = sinks.get_mut(*e) {
                    a.set_volume(Volume::Linear(fall(26.0)));
                    t.translation = beside;
                }
                if *left <= 0.0 || stop {
                    commands.entity(*e).try_despawn();
                    v.shot = None;
                }
            }
        }
        // tumutunog lang habang nakaapak sa preno; laging mula sa simula
        let brake = jeep && c.now.brake || matches!(c.now.kind, Ride::Hukay | Ride::Dozer) && c.now.speed < -0.25;
        match (brake, v.alarm) {
            (true, None) => v.alarm = Some(commands.spawn((AudioPlayer::new(snd.get(if jeep { "preno" } else { "atras" })), looped(0.8 * fall(14.0) / set.volume.max(0.01)), Transform::from_translation(beside))).id()),
            (false, Some(e)) => {
                commands.entity(e).try_despawn();
                v.alarm = None;
            }
            (true, Some(e)) => {
                if let Ok((mut a, mut t)) = sinks.get_mut(e) {
                    a.set_volume(Volume::Linear(0.8 * fall(14.0)));
                    t.translation = beside;
                }
            }
            _ => {}
        }
    }
}

/// Paano sasakay kapag pinindot ang F.
#[derive(Clone, Copy, PartialEq)]
pub enum Hop {
    Drive,
    Ride,
    /// Sa estribo sa likod ng jeep.
    Hang,
    /// Nakataob: itayo muna.
    Tayo,
}
/// Sasakyang masasakyan sa tabi mo: ang nasa harap ng tingin.
pub fn beside(s: &Session, wish: &Wish) -> Option<(u8, Ride, Hop)> {
    let me = s.me.filter(|m| m.mode == Mode::Walk && m.vault.is_none() && !m.down)?;
    let dir = look_dir(wish.yaw, 0.0);
    s.cars.iter().filter(|c| c.1.hp > 0).filter_map(|(id, c)| {
        let st = c.now.kind.stats();
        let (d, to) = st.hull.iter().map(|(x, z)| c.now.at(*x, 0.0, *z) - me.pos).map(|v| (v.length() - st.radius, v)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let face = to.with_y(0.0).normalize_or(dir).dot(dir);
        let on = || s.remotes.iter().filter_map(|(k, r)| r.now.map(|v| (*k, v))).filter(|(_, v)| v.flags & F_ALIVE != 0 && v.seat.is_some_and(|x| x.car == *id));
        // hindi masasakyan ang may sakay na kalaban
        let foe = on().any(|(k, _)| !s.mate(k));
        let seat = |n: u8| on().any(|(_, v)| v.seat.is_some_and(|x| x.seat == n));
        let rear = (c.now.rot().inverse() * (me.pos - c.now.pos)).z > 2.9;
        let hop = if c.now.nakataob() { Hop::Tayo } else if !seat(0) { Hop::Drive } else if st.seats.len() > HANG as usize && rear && !(seat(HANG) && seat(HANG + 1)) { Hop::Hang } else { Hop::Ride };
        (d < 1.5 && face > 0.35 && !foe).then_some((d, (*id, c.now.kind, hop)))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}

/// Isang buga ng maitim na usok mula sa tambutso.
fn blow(fx: &mut Fx, at: Vec3, back: Vec3, vel: Vec3, n: i32, time: f32) {
    let k = (time * 37.0 + n as f32 * 2.1).sin();
    let g = 0.13 + 0.05 * k.abs();
    let at = at + (back * 3.4 + Vec3::Y * 0.6) * (n - 1) as f32 * 0.045;
    fx.soot(at, back * (2.4 + k) + Vec3::new(0.5 * k, 2.8 + 0.6 * k, 0.3) + vel * 0.35, 0.28, 1.7, 2.0 + 0.6 * k.abs(), Color::srgba(g, g * 0.97, g * 0.94, 0.42));
}

/// Tankeng nakasabit pa sa parachute; hindi pa ito sasakyan sa server.
#[derive(Component)]
pub struct Hulog;
/// Sasakyang para sa larawan lang.
#[derive(Component)]
pub struct Parade;
/// Ang unang jeep sa mga larawan ay laging bumobomba.
pub fn parade(q: Query<(&CarBody, &Transform), With<Parade>>, mut fx: Fx, time: Res<Time>) {
    for (_, t) in q.iter().filter(|c| c.0.id == 0) {
        for n in 1..3 {
            blow(&mut fx, t.transform_point(Vec3::new(TAMBUTSO.x, TAMBUTSO.y, -TAMBUTSO.z)), t.rotation * Vec3::Z, Vec3::ZERO, n, time.elapsed_secs());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn track_links_follow_the_belt() {
        for kind in [Ride::Tank, Ride::Hukay, Ride::Dozer] {
            let u = Uod::of(kind).unwrap();
            assert!((0.17..0.22).contains(&u.gap) && u.n > 30, "{kind:?} {} {}", u.gap, u.n);
            let mid = (0..u.n).map(|k| u.at(k as f32 * u.gap, 1.0).translation).sum::<Vec3>() / u.n as f32;
            for k in 0..u.n * 8 {
                let s = k as f32 * u.gap / 8.0;
                let (a, b) = (u.at(s, 1.0), u.at(s + 0.01, 1.0));
                // walang talon, at nakaharap palabas ang ngipin
                assert!((0.007..0.0105).contains(&a.translation.distance(b.translation)) && a.rotation.angle_between(b.rotation) < 0.12, "{kind:?} {s}");
                let out = a.rotation * Vec3::Y;
                assert!(out.dot((a.translation - mid) * Vec3::new(0.0, 3.0, 1.0)) > 0.0, "{kind:?} {s} {out:.2}");
                // nasa ilalim: paurong ang takbo habang umaabante ang sasakyan, kaya hindi dumudulas sa lupa
                if a.translation.y < 0.04 { assert!(b.translation.z > a.translation.z); }
            }
            // magkadikit ang dulo at simula
            assert!(u.at(0.0, 1.0).translation.distance(u.at(u.gap * u.n as f32 - 0.001, 1.0).translation) < 0.01);
        }
    }
}
