//! Mga punong natutumba at mga kubong gumuguho o nasusunog. Ang server ang nagsasabi kung ano ang nasira (`ServerMsg::Sira`);
//! dito lang ang galaw. Ang orihinal na piraso ay itinatago lang, kaya buo ulit ang lahat sa susunod na laban.
use crate::assets::Library;
use crate::fx::{Fx, Sfx};
use crate::isla::{Isla, Kits, PLANT_REACH};
use crate::session::{GameMsg, Session};
use crate::settings::{Quality, Settings};
use crate::view::MainCam;
use bevy::asset::RenderAssetUsages;
use bevy::audio::{PlaybackSettings, SpatialScale, Volume};
use bevy::camera::visibility::VisibilityRange;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use rand::Rng;
use shared::net::ServerMsg;
use shared::{World as Mundo, *};
use std::collections::{HashMap, VecDeque};

/// Piraso ng isang nasisirang bagay (numero sa `World::marupok`).
#[derive(Component)]
pub struct Buo(pub u16);

/// Isang tipak ng kubo: mesh na nakagitna sa sarili, material, gitna at paano ito humihiga.
struct Tipak {
    mesh: Handle<Mesh>,
    mat: String,
    at: Vec3,
    half: Patag,
}
/// Mga labi ng isang nasirang bagay.
#[derive(Default)]
struct Labi {
    parts: Vec<Entity>,
    fire: Option<Entity>,
    /// Tick kung kailan nagliyab, at kung uling na ang mga piraso.
    lit: Option<u32>,
    black: bool,
    /// Bumagsak o gumuho na.
    down: bool,
    /// Hula lang ng sariling client: gaano na katagal hinihintay ang server.
    guess: Option<f32>,
}
#[derive(Resource, Default)]
pub struct Sirain {
    all: HashMap<u16, Labi>,
    order: VecDeque<u16>,
    kits: HashMap<String, Vec<Tipak>>,
    stump: Option<[Handle<Mesh>; 2]>,
    /// Huling pagsabog: posisyon at segundo na ang lumipas.
    blasts: Vec<(Vec3, f32)>,
}

/// Punong natutumba: umiikot sa pinagbalian.
#[derive(Component)]
pub struct Tumba {
    base: Vec3,
    dir: Vec3,
    turn: Quat,
    scale: f32,
    /// Taas ng pinagbalian at haba ng puno.
    cut: f32,
    tall: f32,
    angle: f32,
    speed: f32,
    rest: f32,
    hits: u8,
    leaf: bool,
    /// Poste ng kuryente: puwesto nito sa `World::objects`.
    pub poste: Option<u32>,
}
/// Tipak na nahuhulog mula sa kubo.
#[derive(Component)]
pub struct Guho {
    from: Transform,
    to: Transform,
    t: f32,
    long: f32,
    hop: f32,
}
/// Lugar na nagliliyab: mga dila ng apoy at maitim na usok sa loob ng kahong ito.
#[derive(Component)]
pub struct Siga {
    pub half: Vec3,
    pub t: f32,
    /// Segundo hanggang mamatay, at hanggang lumakas.
    pub life: f32,
    pub grow: f32,
    pub size: f32,
    /// Dila ng apoy bawat segundo, at bilis nito pataas.
    pub rate: f32,
    pub up: f32,
    owe: f32,
}
impl Siga {
    pub fn new(half: Vec3, life: f32, size: f32, rate: f32) -> Siga {
        Siga { half, t: 0.0, life, grow: 0.4, size, rate, up: 1.3, owe: 0.0 }
    }
}
/// Apoy na may ilaw at tunog; ang `Siga` ang nagpapagalaw.
pub fn siga(c: &mut Commands, snd: &crate::fx::Sounds, at: Vec3, s: Siga) -> Entity {
    let range = 9.0 + s.half.length() * 2.5;
    c.spawn((s, PointLight { color: Color::srgb(1.0, 0.52, 0.18), intensity: 0.0, range, ..default() }, AudioPlayer::new(snd.get("apoy")), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)).with_spatial(true).with_spatial_scale(SpatialScale::new(0.0)), Transform::from_translation(at), Visibility::default())).id()
}
#[allow(clippy::type_complexity)]
pub fn sigaan(mut q: Query<(Entity, &mut Siga, &GlobalTransform, &mut PointLight, Option<&mut SpatialAudioSink>)>, mut fx: Fx, mut commands: Commands, time: Res<Time>, set: Res<Settings>, cam: Query<&GlobalTransform, With<MainCam>>) {
    let dt = time.delta_secs().min(0.1);
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let mut r = rand::rng();
    for (e, mut s, g, mut l, sink) in &mut q {
        s.t += dt;
        if s.t > s.life {
            commands.entity(e).try_despawn();
            continue;
        }
        let at = g.translation();
        let k = (s.t / s.grow).min(1.0) * ((s.life - s.t) / (s.life * 0.3)).clamp(0.0, 1.0);
        let n = s.t * 12.0 + at.x;
        l.intensity = 260_000.0 * s.size * s.size * k * (0.80 + 0.13 * n.sin() + 0.09 * (n * 2.3).cos());
        let far = at.distance(eye);
        if let Some(mut a) = sink {
            a.set_volume(Volume::Linear(set.volume * 1.1 * k / (1.0 + (far / (6.0 + 5.0 * s.size)).powf(1.7))));
        }
        if far > 260.0 {
            continue;
        }
        let thin = if set.quality == Quality::Low { 0.5 } else { 1.0 } * if far > 70.0 { 0.45 } else { 1.0 };
        s.owe += dt * s.rate * k.max(0.15) * thin;
        while s.owe >= 1.0 {
            s.owe -= 1.0;
            let p = g.transform_point(Vec3::new(r.random_range(-1.0..1.0), r.random_range(-1.0..1.0), r.random_range(-1.0..1.0)) * s.half);
            let size = s.size * r.random_range(0.6..1.25) * (0.45 + 0.55 * k);
            fx.flame(p + Vec3::Y * size * 0.32, Vec3::new(0.12, s.up * r.random_range(0.7..1.3), 0.06), size, r.random_range(0.40..0.78));
            if r.random_bool(0.13) {
                let g = r.random_range(0.045..0.085);
                fx.soot(p + Vec3::Y * size, Vec3::new(0.45, 1.9 + 0.5 * s.up, 0.22), 0.75 * s.size, 1.35 * s.size, 2.6, Color::srgba(g, g * 0.96, g * 0.92, 0.42 * k));
            }
        }
    }
}

fn data(m: &Mesh) -> Option<(Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u32>)> {
    let f3 = |a: Option<&VertexAttributeValues>| match a { Some(VertexAttributeValues::Float32x3(v)) => Some(v.clone()), _ => None };
    let uv = match m.attribute(Mesh::ATTRIBUTE_UV_0) { Some(VertexAttributeValues::Float32x2(v)) => v.clone(), _ => return None };
    let ix = match m.indices()? { Indices::U16(v) => v.iter().map(|i| *i as u32).collect(), Indices::U32(v) => v.clone() };
    Some((f3(m.attribute(Mesh::ATTRIBUTE_POSITION))?, f3(m.attribute(Mesh::ATTRIBUTE_NORMAL))?, uv, ix))
}
/// Hatiin ang mesh sa magkakahiwalay na tabla at poste; ang maliliit na magkakatabi ay pinagsasama.
fn hatiin(m: &Mesh, cell: f32) -> Vec<(Mesh, Vec3, Patag)> {
    let Some((p, n, uv, ix)) = data(m) else { return vec![] };
    // pagdugtungin ang mga vertex na nasa iisang puwesto
    let mut seat: HashMap<[i32; 3], usize> = HashMap::new();
    let mut root: Vec<usize> = (0..p.len()).collect();
    fn find(r: &mut [usize], mut i: usize) -> usize {
        while r[i] != i {
            r[i] = r[r[i]];
            i = r[i];
        }
        i
    }
    for (i, v) in p.iter().enumerate() {
        let k = v.map(|x| (x * 500.0).round() as i32);
        let j = *seat.entry(k).or_insert(i);
        let (a, b) = (find(&mut root, i), find(&mut root, j));
        root[a] = b;
    }
    for t in ix.chunks_exact(3) {
        for k in 1..3 {
            let (a, b) = (find(&mut root, t[0] as usize), find(&mut root, t[k] as usize));
            root[a] = b;
        }
    }
    let mut span: HashMap<usize, (Vec3, Vec3)> = HashMap::new();
    for (i, v) in p.iter().enumerate() {
        let r = find(&mut root, i);
        let e = span.entry(r).or_insert((Vec3::MAX, Vec3::MIN));
        *e = (e.0.min(Vec3::from(*v)), e.1.max(Vec3::from(*v)));
    }
    let mut groups: HashMap<[i32; 4], Vec<u32>> = HashMap::new();
    for t in ix.chunks_exact(3) {
        let r = find(&mut root, t[0] as usize);
        let (a, b) = span[&r];
        let c = (a + b) * 0.5;
        // malaki: sarili niyang tipak
        let key = if (b - a).max_element() > cell { [r as i32, i32::MIN, 0, 0] } else { [(c.x / cell).floor() as i32, (c.y / cell).floor() as i32, (c.z / cell).floor() as i32, 1] };
        groups.entry(key).or_default().extend_from_slice(t);
    }
    let mut keys: Vec<_> = groups.keys().copied().collect();
    keys.sort();
    let mut out = vec![];
    for key in keys {
        let v = |i: &u32| Punto { p: Vec3::from(p[*i as usize]), n: Vec3::from(n[*i as usize]), uv: Vec2::from(uv[*i as usize]) };
        let mut todo = vec![groups[&key].iter().map(v).collect::<Vec<_>>()];
        // ang malaking dingding, bubong o mahabang kawayan ay hinahati pa sa mas maliliit
        while let Some(list) = todo.pop() {
            let (lo, hi) = list.iter().fold((Vec3::MAX, Vec3::MIN), |a, v| (a.0.min(v.p), a.1.max(v.p)));
            let size = hi - lo;
            let ax = size.max_position();
            let long = if size[(ax + 1) % 3].max(size[(ax + 2) % 3]) < 0.25 { cell * 2.0 } else { cell * 1.35 };
            if size[ax] > long && out.len() + todo.len() < 110 {
                // bahagyang hindi pantay ang putol
                let h = ((lo + hi).dot(Vec3::new(12.98, 78.23, 37.71)).sin() * 43758.5).fract();
                let at = lo[ax] + size[ax] * (0.5 + 0.13 * h);
                let (a, b) = (putol(&list, ax, at, 1.0), putol(&list, ax, at, -1.0));
                if !a.is_empty() && !b.is_empty() {
                    todo.extend([a, b]);
                    continue;
                }
            }
            out.push(tipunin(&list, (lo + hi) * 0.5));
        }
    }
    out
}
#[derive(Clone, Copy)]
struct Punto {
    p: Vec3,
    n: Vec3,
    uv: Vec2,
}
/// Mga tatsulok sa isang panig ng patag na putol.
fn putol(list: &[Punto], ax: usize, at: f32, side: f32) -> Vec<Punto> {
    let mut out = vec![];
    for t in list.chunks_exact(3) {
        let mut poly: Vec<Punto> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let (da, db) = ((a.p[ax] - at) * side, (b.p[ax] - at) * side);
            if da >= 0.0 { poly.push(a); }
            if da * db < 0.0 {
                let f = da / (da - db);
                poly.push(Punto { p: a.p.lerp(b.p, f), n: a.n.lerp(b.n, f), uv: a.uv.lerp(b.uv, f) });
            }
        }
        for k in 2..poly.len() { out.extend([poly[0], poly[k - 1], poly[k]]); }
    }
    out
}
/// Mesh na nakagitna sa `mid`, at ang patag na panig nito: direksyon at kapal, saka kalahating haba.
fn tipunin(list: &[Punto], mid: Vec3) -> (Mesh, Vec3, Patag) {
    let mut face: Vec<(Vec3, f32)> = vec![];
    for t in list.chunks_exact(3) {
        let c = (t[1].p - t[0].p).cross(t[2].p - t[0].p);
        let (a, d) = (c.length(), c.normalize_or_zero());
        match face.iter_mut().find(|f| f.0.dot(d).abs() > 0.96) { Some(f) => f.1 += a, None => face.push((d, a)) }
    }
    let up = face.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(Vec3::Y, |f| f.0).normalize_or(Vec3::Y);
    let thick = list.iter().map(|v| (v.p - mid).dot(up).abs()).fold(0.0, f32::max);
    let long = list.iter().map(|v| v.p.distance(mid)).fold(0.0, f32::max);
    let n = list.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, list.iter().map(|v| (v.p - mid).to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, list.iter().map(|v| v.n.normalize_or(Vec3::Y).to_array()).collect::<Vec<_>>()).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, list.iter().map(|v| v.uv.to_array()).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32((0..n as u32).collect()));
    m.generate_tangents().ok();
    (m, mid, Patag { up, thick, long })
}
/// Paano nakahiga ang isang tipak: panig na nakaharap sa itaas, kalahating kapal, at layo ng dulo.
#[derive(Component, Clone, Copy, Debug)]
pub struct Patag {
    up: Vec3,
    thick: f32,
    long: f32,
}
/// Tuod: hindi pantay ang bali sa itaas. Unang mesh = balat, ikalawa = kahoy sa loob. Radius na 1, taas na mga 1.
fn tuod() -> [Mesh; 2] {
    let n = 12;
    let h = |k: usize| 0.80 + 0.30 * (k as f32 * 2.4).sin() + 0.16 * (k as f32 * 5.1 + 1.0).cos();
    let (mut p, mut nn, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    for k in 0..=n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        for (y, r) in [(-0.3, 1.18), (h(k % n), 1.0)] {
            p.push((d * r).with_y(y).to_array());
            nn.push(d.to_array());
            uv.push([k as f32 / n as f32 * 2.0, y * 0.5]);
        }
        if k < n {
            let i = k as u32 * 2;
            ix.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
        }
    }
    let make = |p: Vec<[f32; 3]>, n: Vec<[f32; 3]>, u: Vec<[f32; 2]>, i: Vec<u32>| {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, u).with_inserted_indices(Indices::U32(i));
        m.generate_tangents().ok();
        m
    };
    let side = make(p, nn, uv, ix);
    let (mut p, mut nn, mut uv, mut ix) = (vec![[0.0, 0.62, 0.0]], vec![[0.0, 1.0, 0.0]], vec![[0.5, 0.5]], vec![]);
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        p.push([a.cos(), h(k), a.sin()]);
        nn.push(Vec3::new(-a.cos() * 0.5, 1.0, -a.sin() * 0.5).normalize().to_array());
        uv.push([0.5 + a.cos() * 0.3, 0.5 + a.sin() * 0.3]);
        ix.extend([0, (k as u32 + 1) % n as u32 + 1, k as u32 + 1]);
    }
    [side, make(p, nn, uv, ix)]
}

fn flat(yaw: f32) -> Vec3 {
    look_dir(yaw, 0.0)
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Gamit<'w, 's> {
    commands: Commands<'w, 's>,
    st: ResMut<'w, Sirain>,
    kits: Res<'w, Kits>,
    lib: Res<'w, Library>,
    meshes: ResMut<'w, Assets<Mesh>>,
    snd: Res<'w, crate::fx::Sounds>,
}
impl Gamit<'_, '_> {
    fn piece(&mut self, mesh: Handle<Mesh>, mat: &str, tint: u8, t: Transform, r: VisibilityRange) -> Entity {
        let mut e = self.commands.spawn((Mesh3d(mesh), t, r));
        if mat == "foliage" { e.insert(MeshMaterial3d(self.lib.leaves.clone())); } else { e.insert(MeshMaterial3d(self.lib.tinted(mat, tint))); }
        e.id()
    }
    fn tuod(&mut self) -> [Handle<Mesh>; 2] {
        if self.st.stump.is_none() {
            let [a, b] = tuod();
            self.st.stump = Some([self.meshes.add(a), self.meshes.add(b)]);
        }
        self.st.stump.clone().unwrap()
    }
    fn tipak(&mut self, name: &str) {
        if self.st.kits.contains_key(name) {
            return;
        }
        let mut out = vec![];
        for (mesh, mat) in self.kits.all.get(name).and_then(|k| k.lod.first()).into_iter().flatten() {
            let Some(m) = self.meshes.get(mesh).cloned() else { continue };
            for (m, at, half) in hatiin(&m, 0.9) {
                out.push(Tipak { mesh: self.meshes.add(m), mat: mat.clone(), at, half });
            }
        }
        self.st.kits.insert(name.to_string(), out);
    }
    /// Mga tipak ng gusali sa dati nitong puwesto.
    fn spawn_parts(&mut self, w: &Mundo, m: &Marupok, black: bool) -> Vec<Entity> {
        let o = &w.objects[m.of as usize];
        let name = format!("i_{}", o.prefab);
        self.tipak(&name);
        let t = Transform::from_translation(o.pos).with_rotation(Quat::from_rotation_y(o.rot as f32 * std::f32::consts::FRAC_PI_2));
        let list: Vec<_> = self.st.kits[&name].iter().map(|k| (k.mesh.clone(), k.mat.clone(), k.at, k.half)).collect();
        let r = VisibilityRange { start_margin: 0.0..0.0, end_margin: 260.0..300.0, use_aabb: false };
        list.into_iter().map(|(mesh, mat, at, half)| {
            // ang kongkreto at bakal ay umiitim lang, hindi nagbabaga
            let mat = if black { "sunog_baga".to_string() } else { mat };
            let e = self.piece(mesh, &mat, o.tint, t * Transform::from_translation(at), r.clone());
            self.commands.entity(e).insert(half);
            e
        }).collect()
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn update(
    mut g: Gamit, mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, isla: Res<Isla>, time: Res<Time>, mut fx: Fx, mut sfx: Sfx, cam: Query<&GlobalTransform, With<MainCam>>,
    mut whole: Query<(&Buo, &mut Visibility), Without<crate::assets::ViewModelRoot>>, demo: Option<ResMut<Subok>>,
) {
    let w = &isla.0;
    let dt = time.delta_secs();
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let tick = session.as_ref().map_or(540.0, |s| s.now());
    for b in &mut g.st.blasts { b.1 += dt; }
    g.st.blasts.retain(|b| b.1 < 0.5);
    // ano ang masisira ngayon: numero, direksyon, sunog ba, tapos na ba (wala nang galaw), hula lang ba
    let mut now: Vec<(u16, f32, bool, bool, bool)> = vec![];
    let mut lit: Vec<(u16, u32)> = vec![];
    let mut show: Option<Vec<u16>> = None;
    if let Some(mut d) = demo {
        now.extend(d.0.drain(..).map(|x| (x.0, x.1, x.2, x.3, false)));
        for x in d.1.drain(..) { lit.push((x, 0)); }
    }
    for m in msgs.read() {
        match m {
            GameMsg::Net(ServerMsg::Boom { pos, .. }) => g.st.blasts.push((*pos, 0.0)),
            GameMsg::Net(ServerMsg::Sira { id, yaw, sunog }) => {
                w.sira(*id);
                now.push((*id, *yaw, *sunog, false, false));
            }
            GameMsg::Net(ServerMsg::Liyab { id, tick }) => lit.push((*id, *tick)),
            GameMsg::Net(ServerMsg::MgaSira(list)) => {
                // simula: ibalik ang lahat, tapos ilagay ang mga sira na
                w.buo();
                now.clear();
                for (_, l) in g.st.all.drain().collect::<Vec<_>>() {
                    for e in l.parts.into_iter().chain(l.fire) { g.commands.entity(e).try_despawn(); }
                }
                g.st.order.clear();
                for (id, yaw) in list {
                    w.sira(*id);
                    now.push((*id, *yaw, false, true, false));
                }
                show = Some(list.iter().map(|x| x.0).collect());
            }
            GameMsg::Sim(SimEvent::Sira(id)) => {
                let yaw = session.as_ref().and_then(|s| s.me).and_then(|m| m.car).map_or(0.0, |c| c.yaw + if c.speed < 0.0 { std::f32::consts::PI } else { 0.0 });
                now.push((*id, yaw, false, false, true));
            }
            _ => {}
        }
    }
    let mut hide: Vec<u16> = vec![];
    let mut back: Vec<u16> = vec![];
    for (id, t) in lit {
        let l = g.st.all.entry(id).or_default();
        if l.lit.is_none() && !l.down { l.lit = Some(t); }
    }
    // mga nagliliyab: apoy sa labas, tapos nagiging uling ang mga piraso
    let burning: Vec<(u16, u32)> = g.st.all.iter().filter(|x| !x.1.down).filter_map(|x| Some((*x.0, x.1.lit?))).collect();
    for (id, from) in burning {
        let Some(m) = w.marupok.get(id as usize).copied() else { continue };
        let old = ((tick - from as f32) * DT).max(0.0);
        if g.st.all[&id].fire.is_none() {
            let half = (m.max - m.min) * Vec3::new(0.46, 0.34, 0.46);
            let at = (m.min + m.max) * 0.5 + Vec3::Y * (m.max.y - m.min.y) * 0.10;
            let mut s = Siga::new(half, 18.5, 1.9, 58.0);
            (s.grow, s.t) = (6.0, old.min(12.0));
            let e = siga(&mut g.commands, &g.snd, at, s);
            g.st.all.get_mut(&id).unwrap().fire = Some(e);
        }
        if old > 7.0 && !g.st.all[&id].black {
            let parts = g.spawn_parts(w, &m, true);
            let l = g.st.all.get_mut(&id).unwrap();
            (l.parts, l.black) = (parts, true);
            hide.push(id);
        }
    }
    for (id, yaw, sunog, done, guess) in now {
        let Some(m) = w.marupok.get(id as usize).copied() else { continue };
        if let Some(l) = g.st.all.get_mut(&id).filter(|l| l.down) {
            // nauna na ang hula natin; kinumpirma lang ng server
            if !guess { l.guess = None; }
            continue;
        }
        let mid = (m.min + m.max) * 0.5;
        let far = mid.distance(eye);
        let dir = flat(yaw);
        let blast = g.st.blasts.iter().any(|b| b.0.distance(b.0.clamp(m.min, m.max)) < 6.0);
        debug!("sira {id} {:?} sa {mid:.1} layo {far:.0} hula {guess}", m.tibay);
        let mut l = g.st.all.remove(&id).unwrap_or_default();
        l.down = true;
        l.guess = guess.then_some(0.0);
        if m.tibay.tree() {
            let p = w.plants[m.of as usize];
            let (kind, r, tall) = PLANTS[p.kind as usize];
            let (cut, tall) = (if m.tibay == Tibay::Kawayan { 0.12 } else { 0.42 }, tall * p.scale * if m.tibay == Tibay::Niyog { 1.0 } else { 1.15 });
            // hanggang saan babagsak: sundan ang hilig ng lupa; ang malagong dahon ay sumasalo
            let reach = tall * 0.7;
            let end = p.pos + dir * reach;
            let slope = ((p.pos.y + cut - w.height(end.x, end.z)) / reach).atan();
            let prop = match m.tibay { Tibay::Malaki => 0.24, Tibay::Kawayan => 0.16, Tibay::Saging => 0.07, _ => 0.05 };
            let rest = (std::f32::consts::FRAC_PI_2 + slope - prop).clamp(0.6, 2.1);
            let f = Tumba { base: p.pos, dir, turn: Quat::from_rotation_y(p.yaw), scale: p.scale, cut, tall, angle: if done { rest } else { 0.02 }, speed: if blast { 1.5 } else { 0.75 }, rest, hits: if done { 9 } else { 0 }, leaf: true, poste: None };
            let t = f.lagay();
            let root = g.commands.spawn((f, t, Visibility::default())).id();
            let lods = g.kits.all.get(&format!("h_{kind}")).map(|k| k.lod.clone()).unwrap_or_default();
            let reach = PLANT_REACH[p.kind as usize];
            for (i, parts) in lods.iter().take(2).enumerate() {
                let v = |a: f32| if a <= 0.0 { 0.0..0.0 } else { a..a * 1.12 };
                let range = VisibilityRange { start_margin: v(if i == 0 { 0.0 } else { reach[0] }), end_margin: v(if i == 0 { reach[0] } else { 420.0 }), use_aabb: false };
                for (mesh, mat) in parts {
                    let e = g.piece(mesh.clone(), mat, 0, Transform::IDENTITY, range.clone());
                    g.commands.entity(root).add_child(e);
                }
            }
            l.parts.push(root);
            let mesh = g.tuod();
            let soft = matches!(m.tibay, Tibay::Saging | Tibay::Kawayan);
            for (mesh, mat) in mesh.into_iter().zip(if soft { ["foliage_stem", "foliage_stem"] } else { ["bark", "wood"] }) {
                let r = r * p.scale * 0.98;
                l.parts.push(g.piece(mesh, mat, 0, Transform::from_translation(p.pos).with_rotation(Quat::from_rotation_y(p.yaw)).with_scale(Vec3::new(r, cut, r)), VisibilityRange { start_margin: 0.0..0.0, end_margin: 90.0..110.0, use_aabb: false }));
            }
            if !done && far < 400.0 {
                sfx.far(if soft { "kaluskos" } else { "bali" }, 1.1, p.pos + Vec3::Y, 26.0);
                fx.splinters(p.pos + Vec3::Y * cut, dir, if soft { Vec3::new(0.10, 0.16, 0.04) } else { Vec3::new(0.34, 0.24, 0.13) });
                fx.leaves(p.pos + Vec3::Y * tall * 0.85, tall * 0.22);
            }
        } else if m.tibay == Tibay::Poste {
            // buong poste ang natutumba, mula sa bali malapit sa lupa
            let o = &w.objects[m.of as usize];
            let turn = Quat::from_rotation_y(o.rot as f32 * std::f32::consts::FRAC_PI_2);
            let (cut, tall) = (0.22, m.max.y - m.min.y);
            let end = o.pos + dir * tall * 0.8;
            let slope = ((o.pos.y + cut - w.height(end.x, end.z)) / (tall * 0.8)).atan();
            let rest = (std::f32::consts::FRAC_PI_2 + slope - 0.035).clamp(0.6, 2.1);
            let f = Tumba { base: o.pos, dir, turn, scale: 1.0, cut, tall, angle: if done { rest } else { 0.02 }, speed: if blast { 1.3 } else { 0.8 }, rest, hits: if done { 9 } else { 0 }, leaf: true, poste: Some(m.of) };
            let t = f.lagay();
            let root = g.commands.spawn((f, t, Visibility::default())).id();
            let lods = g.kits.all.get(&format!("i_{}", o.prefab)).map(|k| k.lod.clone()).unwrap_or_default();
            let n = lods.len();
            for (i, parts) in lods.iter().enumerate() {
                let v = |a: f32| if a <= 0.0 { 0.0..0.0 } else { a..a * 1.12 };
                let range = VisibilityRange { start_margin: v(if i == 0 { 0.0 } else { 60.0 }), end_margin: v(if i + 1 == n { 520.0 } else { 60.0 }), use_aabb: false };
                for (mesh, mat) in parts {
                    // patay na ang ilaw
                    let e = g.piece(mesh.clone(), if mat == "lampglow" { "dark" } else { mat }, o.tint, Transform::IDENTITY, range.clone());
                    g.commands.entity(root).add_child(e);
                }
            }
            l.parts.push(root);
            let metal = o.prefab == "poste";
            if !metal {
                let mesh = g.tuod();
                for mesh in mesh {
                    l.parts.push(g.piece(mesh, "concrete", 0, Transform::from_translation(o.pos).with_rotation(turn).with_scale(Vec3::new(0.17, cut, 0.17)), VisibilityRange { start_margin: 0.0..0.0, end_margin: 90.0..110.0, use_aabb: false }));
                }
            }
            if !done && far < 400.0 {
                sfx.far("bali", 1.2, o.pos + Vec3::Y, 30.0);
                fx.splinters(o.pos + Vec3::Y * 0.4, dir, Vec3::new(0.50, 0.49, 0.46));
                fx.thud(o.pos + Vec3::Y * 0.2, 0.7);
            }
        } else {
            if let Some(e) = l.fire.take() { g.commands.entity(e).try_despawn(); }
            if l.parts.is_empty() {
                l.parts = g.spawn_parts(w, &m, sunog);
            }
            let hut = m.tibay == Tibay::Kubo;
            let force = if sunog { 0.25 } else if blast { 2.4 } else if hut { 1.0 } else { 1.9 };
            g.commands.queue(Bumagsak { parts: l.parts.clone(), mid, dir, force, done, sunog, low: m.min.y, world: w.clone() });
            if !done && far < 400.0 {
                sfx.far(if hut { "guho" } else { "bali" }, if hut { 1.3 } else { 0.9 }, mid, 34.0);
                fx.collapse(mid.with_y(m.min.y + 0.4), (m.max - m.min).with_y(0.0).length() * 0.5, sunog);
                if !sunog { fx.splinters(mid, dir, Vec3::new(0.42, 0.32, 0.18)); }
                if sunog || blast && hut {
                    let mut s = Siga::new(Vec3::new((m.max.x - m.min.x) * 0.36, 0.15, (m.max.z - m.min.z) * 0.36), 15.0, 1.15, 34.0);
                    s.grow = 0.8;
                    l.fire = Some(siga(&mut g.commands, &g.snd, mid.with_y(w.height(mid.x, mid.z) + 0.35), s));
                }
            }
        }
        g.st.all.insert(id, l);
        g.st.order.push_back(id);
        hide.push(id);
    }
    // hulang hindi kinumpirma ng server: ibalik
    let lost: Vec<u16> = g.st.all.iter_mut().filter_map(|(id, l)| {
        let t = l.guess.as_mut()?;
        *t += dt;
        (*t > 2.5).then_some(*id)
    }).collect();
    for id in lost {
        if let Some(l) = g.st.all.remove(&id) {
            for e in l.parts.into_iter().chain(l.fire) { g.commands.entity(e).try_despawn(); }
        }
        g.st.order.retain(|x| *x != id);
        back.push(id);
    }
    // ilan lang ang labi na sabay na nasa mundo
    while g.st.order.len() > 90 {
        let id = g.st.order.pop_front().unwrap();
        if let Some(l) = g.st.all.get_mut(&id) {
            for e in std::mem::take(&mut l.parts) { g.commands.entity(e).try_despawn(); }
        }
    }
    if !hide.is_empty() || !back.is_empty() || show.is_some() {
        for (b, mut v) in &mut whole {
            if let Some(list) = &show && !hide.contains(&b.0) {
                v.set_if_neq(if list.contains(&b.0) { Visibility::Hidden } else { Visibility::Inherited });
            } else if hide.contains(&b.0) {
                v.set_if_neq(Visibility::Hidden);
            } else if back.contains(&b.0) {
                v.set_if_neq(Visibility::Inherited);
            }
        }
    }
}
/// Para sa mga larawan: sirain ito (numero, direksyon, sunog, tapos na), at sindihan ang mga ito.
#[derive(Resource, Default)]
pub struct Subok(pub Vec<(u16, f32, bool, bool)>, pub Vec<u16>);

/// Kalkulahin ang bagsak ng bawat tipak kapag nasa mundo na ang mga ito.
struct Bumagsak {
    parts: Vec<Entity>,
    mid: Vec3,
    dir: Vec3,
    force: f32,
    done: bool,
    sunog: bool,
    low: f32,
    world: std::sync::Arc<Mundo>,
}
impl Command for Bumagsak {
    type Out = ();
    fn apply(self, w: &mut bevy::ecs::world::World) {
        let mut r = rand::rng();
        for (k, e) in self.parts.into_iter().enumerate() {
            let Some((t, s)) = w.get::<Transform>(e).copied().zip(w.get::<Patag>(e).copied()) else { continue };
            if self.sunog && k % 3 == 0 {
                // naging abo na
                w.despawn(e);
                continue;
            }
            let out = (t.translation - self.mid).with_y(0.0).normalize_or(self.dir);
            let go = out * r.random_range(0.1..0.9) * self.force.max(0.4) + self.dir * r.random_range(0.2..1.7) * self.force;
            let p = t.translation + go;
            // nakapatag sa lupa, bahagyang nakasandal sa ibang piraso
            let up = if (t.rotation * s.up).y < 0.0 { -s.up } else { s.up };
            let n = self.world.normal(p.x, p.z);
            let tilt = r.random_range(0.0..0.20f32) * (0.8 / s.long.max(0.4)).min(1.3);
            let a = r.random_range(0.0..6.28f32);
            let face = (n + Vec3::new(a.cos(), 0.0, a.sin()) * tilt).normalize();
            let lie = Quat::from_axis_angle(face, r.random_range(-3.1..3.1)) * Quat::from_rotation_arc(up, face);
            let y = self.world.height(p.x, p.z).max(self.world.floor(p, 0.05, self.low + 0.6)) + s.thick * 0.9 + tilt * s.long * 0.55 + r.random_range(0.0..0.10) * self.force.min(1.0);
            let drop = (t.translation.y - y).max(0.05);
            let hop = 0.55 * self.force * r.random_range(0.2..1.0);
            let long = (2.0 * (drop + hop) / 9.8f32).sqrt() + 0.25 * hop.sqrt() + 0.12;
            let to = Transform { translation: p.with_y(y), rotation: lie, scale: t.scale };
            if self.done {
                w.entity_mut(e).insert(to);
            } else {
                let wait = r.random_range(0.0..0.22) + (t.translation - self.mid).dot(-self.dir).max(-2.0) * -0.04 / self.force.max(0.5);
                w.entity_mut(e).insert(Guho { from: t, to, t: -wait.max(0.0), long, hop });
            }
        }
    }
}

impl Tumba {
    fn lagay(&self) -> Transform {
        let axis = Vec3::Y.cross(self.dir).normalize_or(Vec3::X);
        let q = Quat::from_axis_angle(axis, self.angle);
        let slide = self.dir * (0.45 + self.cut) * (self.angle / self.rest).min(1.0);
        let hinge = self.base + Vec3::Y * self.cut;
        Transform { translation: hinge + slide - q * Vec3::Y * self.cut, rotation: q * self.turn, scale: Vec3::splat(self.scale) }
    }
}
pub fn galaw(mut commands: Commands, time: Res<Time>, mut trees: Query<(&mut Tumba, &mut Transform), Without<Guho>>, mut bits: Query<(Entity, &mut Guho, &mut Transform), Without<Tumba>>, mut fx: Fx, mut sfx: Sfx, mut feel: ResMut<crate::view::Feel>, cam: Query<&GlobalTransform, With<MainCam>>) {
    let dt = time.delta_secs().min(0.06);
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    for (mut f, mut t) in &mut trees {
        if f.hits >= 4 {
            continue;
        }
        // parang palakol na natutumba: mabagal sa simula, pabilis nang pabilis
        f.speed += 1.5 * 9.8 / f.tall.max(1.5) * f.angle.sin().max(0.05) * dt;
        f.angle += f.speed * dt;
        if f.angle >= f.rest {
            f.angle = f.rest;
            let v = f.speed;
            f.hits += 1;
            f.speed = if f.hits >= 4 || v < 0.25 { f.hits = 4; 0.0 } else { -v * 0.22 };
            if f.hits == 1 || f.hits == 4 && f.leaf {
                f.leaf = false;
                let top = f.base + f.dir * f.tall * 0.75 + Vec3::Y * 0.3;
                let d = top.distance(eye);
                sfx.far("bagsak", 1.0, top, 30.0);
                if d < 300.0 && f.poste.is_some() {
                    fx.thud(top, 1.6);
                } else if d < 300.0 {
                    fx.leaves(top + Vec3::Y * 0.6, f.tall * 0.2);
                    fx.thud(top, f.tall * 0.28);
                }
                feel.shake = feel.shake.max((0.55 - d / 45.0).clamp(0.0, 0.5));
            }
        }
        *t = f.lagay();
    }
    for (e, mut g, mut t) in &mut bits {
        g.t += dt;
        let k = (g.t / g.long).clamp(0.0, 1.0);
        let mut p = g.from.translation.lerp(g.to.translation, k);
        p.y = g.from.translation.y + (g.to.translation.y - g.from.translation.y) * k * k + g.hop * 4.0 * k * (1.0 - k) * 0.6;
        *t = Transform { translation: p, rotation: g.from.rotation.slerp(g.to.rotation, k * k * (3.0 - 2.0 * k)), scale: g.from.scale };
        if g.t >= g.long {
            *t = g.to;
            commands.entity(e).remove::<Guho>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splits_into_separate_boards() {
        let a = Mesh::from(Cuboid::new(2.0, 0.1, 0.2));
        let mut b = Mesh::from(Cuboid::new(2.0, 0.1, 0.2)).translated_by(Vec3::new(0.0, 1.0, 0.0));
        b.merge(&a).unwrap();
        let parts = hatiin(&b, 0.9);
        // dalawang tabla, at nahati pa sa gitna ang bawat isa
        assert_eq!(parts.len(), 4);
        assert!(parts.iter().all(|p| p.2.up.y.abs() > 0.99 && (p.2.thick - 0.05).abs() < 1e-4));
        assert_eq!(parts.iter().filter(|p| p.1.y > 0.9).count(), 2);
    }
}
