//! Mga gusaling nawawasak kada parte: ang butas ay nasa shader (wasak.wesl) ayon sa 3D na larawan ng mga natitirang bahagi.
//! Dito rin ang mga bahaging gumuguho, mga tipak ng semento, alikabok, at ang mga bunton sa lupa. Ang server ang nagsasabi kung ano ang nasira.
use crate::assets::Library;
use crate::fx::{Fx, Sfx};
use crate::isla::{DumiMat, Isla, Kits, Reach};
use crate::session::GameMsg;
use crate::settings::{Quality, Settings};
use crate::view::{Feel, MainCam};
use bevy::asset::{RenderAssetUsages, UntypedAssetId};
use bevy::camera::visibility::VisibilityRange;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, Lightmap, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, Face, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use rand::Rng;
use shared::net::ServerMsg;
use shared::*;
use std::collections::HashMap;

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct WasakExt {
    #[uniform(100)]
    lo: Vec4,
    #[uniform(100)]
    n: Vec4,
    #[uniform(100)]
    back: Mat4,
    #[uniform(100)]
    loob: Vec4,
    #[uniform(100)]
    k: Vec4,
    #[texture(101, dimension = "3d")]
    #[sampler(102)]
    buo: Handle<Image>,
}
impl MaterialExtension for WasakExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/wasak.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/wasak_pre.wesl".into()
    }
}
pub type WasakMat = ExtendedMaterial<StandardMaterial, WasakExt>;

/// Piraso ng gusaling nawawasak: numero sa `World::gusali`, at uri ng loob ayon sa materyal.
#[derive(Component, Clone, Copy)]
pub struct Gusa(pub u16, pub Loob);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Loob {
    Semento,
    Kahoy,
    Bakal,
    /// Salamin, ilaw at iba pang manipis.
    Wala,
}
pub fn loob(mat: &str) -> Loob {
    match mat {
        "glass" | "pane" | "lampglow" | "signs" | "tatak" | "burlap" | "korte" => Loob::Wala,
        "metal" | "steel" | "yero" | "roof" | "rail" | "dark" => Loob::Bakal,
        "wood" | "planks" | "panel" | "paninda" => Loob::Kahoy,
        m if m.starts_with("p_") => Loob::Kahoy,
        _ => Loob::Semento,
    }
}
/// May butas na: nakatago ang dati, at ang kopyang ito (anak niya) ang nakikita.
#[derive(Component)]
pub struct Butasin(Entity);
/// Materyal na pinagmulan.
#[derive(Clone)]
pub enum Dati {
    Dumi(Handle<DumiMat>),
    Payak(Handle<StandardMaterial>),
}
struct Butas {
    mask: Handle<Image>,
    mats: HashMap<(UntypedAssetId, Loob), Handle<WasakMat>>,
    piles: Vec<Entity>,
}
#[derive(Resource, Default)]
pub struct Wasak {
    all: HashMap<u16, Butas>,
    bato: Vec<Handle<Mesh>>,
    bunton: Vec<Handle<Mesh>>,
    /// Kulay ng basag na semento.
    abo: Handle<StandardMaterial>,
    /// Bilang ng mga tipak na nasa mundo.
    ilan: usize,
    /// Hihinging tunog at alikabok ngayong frame: saan, lakas, abot, at lawak ng alikabok (0 = wala).
    ingay: Vec<(Vec3, f32, f32, f32)>,
}
/// Para sa mga larawan at test: butasin ang gusaling ito sa puntong ito, gaano kalawak, at segundo na ang lumipas.
#[derive(Resource, Default)]
pub struct Subok(pub Vec<(u16, Vec3, f32)>);

/// Bahagi ng gusaling bumabagsak.
#[derive(Component)]
pub struct Bagsak {
    t: f32,
    from: Transform,
    /// Gitna, axis ng hilig at bilis nito.
    mid: Vec3,
    axis: Vec3,
    tilt: f32,
    /// Kabuuang bababain, at taas mula sa tatamaan.
    drop: f32,
    gap: f32,
    mat: Handle<WasakMat>,
    lead: bool,
    wide: Vec3,
    hit: bool,
    puff: f32,
}
/// Lumilipad o gumugulong na tipak.
#[derive(Component)]
pub struct Tipak {
    v: Vec3,
    spin: Vec3,
    t: f32,
    life: f32,
    r: f32,
    rest: bool,
}

fn image(n: [usize; 3], data: Vec<u8>) -> Image {
    let mut im = Image::new(Extent3d { width: n[0] as u32, height: n[1] as u32, depth_or_array_layers: n[2] as u32 }, TextureDimension::D3, data, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge, address_mode_v: ImageAddressMode::ClampToEdge, address_mode_w: ImageAddressMode::ClampToEdge, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, ..default()
    });
    im
}
/// 0 = wala na. Ang mga bakanteng bahagi ay buo ang bilang para makinis ang gilid.
fn mask(w: &shared::World, g: usize) -> Image {
    let b = &w.gusali[g];
    let mut d: Vec<u8> = (0..b.uri.len()).map(|i| if w.wala_na(g, i) { 0 } else { 255 }).collect();
    // ang bakante ay sumusunod sa pinakamalapit na laman (mga palamuting walang bangga), maliban kung may katabing buo pa
    let step = |i: usize| {
        let [x, y, z] = b.xyz(i).map(|v| v as i32);
        [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].into_iter().map(move |(a, e, c)| (x + a, y + e, z + c))
            .filter(|(x, y, z)| *x >= 0 && *y >= 0 && *z >= 0 && *x < b.n[0] as i32 && *y < b.n[1] as i32 && *z < b.n[2] as i32).map(|(x, y, z)| b.id(x as usize, y as usize, z as usize))
    };
    let mut near: Vec<Option<bool>> = (0..d.len()).map(|i| (b.uri[i] != 0).then(|| d[i] == 0)).collect();
    let mut todo: std::collections::VecDeque<usize> = (0..d.len()).filter(|i| b.uri[*i] != 0).collect();
    while let Some(i) = todo.pop_front() {
        for j in step(i) {
            if near[j].is_none() {
                near[j] = near[i];
                todo.push_back(j);
            }
        }
    }
    for i in 0..d.len() {
        if b.uri[i] != 0 { continue }
        let gone = step(i).filter(|j| b.uri[*j] != 0 && w.wala_na(g, *j)).count();
        let live = step(i).any(|j| b.uri[j] != 0 && !w.wala_na(g, j));
        if live { if gone >= 2 { d[i] = 60; } } else if near[i] == Some(true) { d[i] = 0; }
    }
    image(b.n, d)
}
fn gawin(base: &StandardMaterial, dirt: f32, wet: f32, kind: Loob, b: &shared::Gusali, buo: Handle<Image>, falling: bool) -> WasakMat {
    let mut base = base.clone();
    let solid = kind != Loob::Wala && matches!(base.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_));
    if matches!(base.alpha_mode, AlphaMode::Opaque) {
        // para may discard din sa depth at anino
        base.alpha_mode = AlphaMode::Mask(0.004);
    }
    if solid && !base.double_sided {
        base.cull_mode = None;
    }
    let c = match kind { Loob::Semento => Vec3::new(0.36, 0.34, 0.31), Loob::Kahoy => Vec3::new(0.30, 0.19, 0.10), _ => Vec3::new(0.12, 0.11, 0.10) };
    let two = base.double_sided || base.cull_mode == Some(Face::Front);
    WasakMat {
        base,
        extension: WasakExt { lo: b.lo.extend(falling as i32 as f32), n: Vec3::new(b.n[0] as f32, b.n[1] as f32, b.n[2] as f32).extend(-1e4), back: Mat4::IDENTITY, loob: c.extend((solid && !two) as i32 as f32), k: Vec4::new(dirt, wet, 0.0, 0.0), buo },
    }
}

/// Basag na bato: kahong baluktot ang mga kanto.
fn tipak(seed: u64) -> Mesh {
    use rand::SeedableRng;
    let mut r = rand::rngs::StdRng::seed_from_u64(seed);
    let (mut p, mut n, mut uv) = (vec![], vec![], vec![]);
    lagyan(&mut r, Vec3::ZERO, Vec3::new(1.0, 0.62, 0.8), Quat::IDENTITY, &mut p, &mut n, &mut uv);
    tapos(p, n, uv)
}
type V3 = Vec<[f32; 3]>;
fn lagyan(r: &mut impl Rng, at: Vec3, half: Vec3, q: Quat, p: &mut V3, n: &mut V3, uv: &mut Vec<[f32; 2]>) {
    let c: Vec<Vec3> = (0..8).map(|k| {
        let s = Vec3::new(if k & 1 == 0 { -1.0 } else { 1.0 }, if k & 2 == 0 { -1.0 } else { 1.0 }, if k & 4 == 0 { -1.0 } else { 1.0 });
        at + q * (s * half * Vec3::new(r.random_range(0.55..1.0), r.random_range(0.55..1.0), r.random_range(0.55..1.0)))
    }).collect();
    let mid = c.iter().sum::<Vec3>() / 8.0;
    for f in [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]] {
        for t in [[0, 1, 2], [0, 2, 3]] {
            let mut v = t.map(|k| c[f[k]]);
            let mut d = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y);
            if d.dot((v[0] + v[1] + v[2]) / 3.0 - mid) < 0.0 { v.swap(1, 2); d = -d; }
            let a = d.abs();
            for x in v {
                p.push(x.to_array());
                n.push(d.to_array());
                uv.push(if a.y > a.x && a.y > a.z { [x.x, x.z] } else if a.x > a.z { [x.z, x.y] } else { [x.x, x.y] });
            }
        }
    }
}
fn tapos(p: V3, n: V3, uv: Vec<[f32; 2]>) -> Mesh {
    let k = p.len() as u32;
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32((0..k).collect()));
    m.generate_tangents().ok();
    m
}
/// Bunton ng guho: 2 m ang lapad, mga 1 ang taas; may nakausling tabla ng semento.
fn bunton(seed: u64) -> Mesh {
    use rand::SeedableRng;
    let mut r = rand::rngs::StdRng::seed_from_u64(seed);
    let (mut p, mut n, mut uv) = (vec![], vec![], vec![]);
    for k in 0..46 {
        let (x, z) = (r.random_range(-1.05..1.05f32), r.random_range(-1.05..1.05f32));
        let big = if k < 12 { 1.0 } else { 0.45 };
        let half = Vec3::new(r.random_range(0.20..0.52), r.random_range(0.10..0.26), r.random_range(0.16..0.42)) * big;
        let y = if k < 12 { r.random_range(0.15..0.72) } else { r.random_range(0.55..0.92) };
        let q = Quat::from_euler(EulerRot::YXZ, r.random_range(0.0..6.28), r.random_range(-0.5..0.5), r.random_range(-0.5..0.5));
        lagyan(&mut r, Vec3::new(x, y, z), half, q, &mut p, &mut n, &mut uv);
    }
    tapos(p, n, uv)
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Kagamitan<'w, 's> {
    commands: Commands<'w, 's>,
    st: ResMut<'w, Wasak>,
    lib: Res<'w, Library>,
    kits: Res<'w, Kits>,
    set: Res<'w, Settings>,
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    mats: ResMut<'w, Assets<WasakMat>>,
    dumi: Res<'w, Assets<DumiMat>>,
    std: ResMut<'w, Assets<StandardMaterial>>,
}
impl Kagamitan<'_, '_> {
    fn hugis(&mut self) {
        if self.st.bato.is_empty() {
            let mut m = self.std.get(&self.lib.tinted("concrete", 0)).cloned().unwrap_or_default();
            m.base_color = Color::linear_rgb(0.40, 0.37, 0.33);
            m.perceptual_roughness = 0.98;
            m.reflectance = 0.2;
            self.st.abo = self.std.add(m);
            self.st.bato = (0..4).map(|k| self.meshes.add(tipak(k + 11))).collect();
            self.st.bunton = (0..3).map(|k| self.meshes.add(bunton(k + 5))).collect();
        }
    }
    /// Bagong larawan ng mga natitira; gisingin ang mga materyal na gumagamit nito.
    fn larawan(&mut self, w: &shared::World, g: u16) {
        let im = mask(w, g as usize);
        match self.st.all.get(&g) {
            Some(b) => {
                self.images.insert(&b.mask, im).ok();
                for h in b.mats.values() { self.mats.get_mut(h); }
            }
            None => {
                let mask = self.images.add(im);
                self.st.all.insert(g, Butas { mask, mats: HashMap::new(), piles: vec![] });
            }
        }
        self.tambak(w, g);
    }
    fn tambak(&mut self, w: &shared::World, g: u16) {
        self.hugis();
        let mat = self.st.abo.clone();
        let old = std::mem::take(&mut self.st.all.get_mut(&g).unwrap().piles);
        for e in old { self.commands.entity(e).try_despawn(); }
        let mut out = vec![];
        for (k, b) in w.mga_bunton(g as usize).enumerate() {
            let mid = (b.min + b.max) * 0.5;
            let floor = w.gusali[g as usize].lo.y + 0.82;
            let h = b.max.y - floor;
            let i = (mid.x * 3.7 + mid.z * 5.1).abs() as usize + k;
            let t = Transform { translation: mid.with_y(floor - 0.06), rotation: Quat::from_rotation_y((i % 4) as f32 * std::f32::consts::FRAC_PI_2), scale: Vec3::new(1.12, h * 1.12 + 0.10, 1.12) };
            let mesh = self.st.bunton[i % self.st.bunton.len()].clone();
            out.push(self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat.clone()), t, VisibilityRange { start_margin: 0.0..0.0, end_margin: 300.0..340.0, use_aabb: false })).id());
        }
        self.st.all.get_mut(&g).unwrap().piles = out;
    }
    fn balat(&mut self, w: &shared::World, g: u16, dati: &Dati, kind: Loob) -> Handle<WasakMat> {
        let (key, base, k) = self.pinagmulan(dati);
        let b = self.st.all.get_mut(&g).unwrap();
        let mask = b.mask.clone();
        if let Some(h) = b.mats.get(&(key, kind)) { return h.clone() }
        let h = self.mats.add(gawin(&base, k.0, k.1, kind, &w.gusali[g as usize], mask, false));
        self.st.all.get_mut(&g).unwrap().mats.insert((key, kind), h.clone());
        h
    }
    fn pinagmulan(&self, d: &Dati) -> (UntypedAssetId, StandardMaterial, (f32, f32)) {
        match d {
            Dati::Dumi(h) => (h.id().untyped(), self.dumi.get(h).map(|m| m.base.clone()).unwrap_or_default(), (1.0, self.dumi.get(h).map_or(0.0, |m| m.extension.k.x))),
            Dati::Payak(h) => (h.id().untyped(), self.std.get(h).cloned().unwrap_or_default(), (0.0, 0.0)),
        }
    }
    /// Mga tipak na tumatalsik mula sa mga bahaging ito.
    fn talsik(&mut self, spots: &[Vec3], from: Option<Vec3>, many: usize) {
        self.hugis();
        let cap = match self.set.quality { Quality::Low => 70, Quality::Medium => 160, _ => 300 };
        let n = if self.set.fx.guho { many } else { many / 4 }.min(cap - self.st.ilan.min(cap));
        if spots.is_empty() { return }
        let mat = self.st.abo.clone();
        let mut r = rand::rng();
        for _ in 0..n {
            let at = spots[r.random_range(0..spots.len())] + Vec3::new(r.random_range(-0.4..0.4), r.random_range(-0.4..0.4), r.random_range(-0.4..0.4));
            let size: f32 = 0.035 + 0.26 * r.random_range(0.0f32..1.0).powi(3);
            let v = match from {
                Some(f) => (at - f).normalize_or(Vec3::Y) * r.random_range(1.5..9.0) + Vec3::Y * r.random_range(0.5..4.0),
                None => Vec3::new(r.random_range(-1.6..1.6), r.random_range(-1.0..0.6), r.random_range(-1.6..1.6)),
            };
            let spin = Vec3::new(r.random_range(-9.0..9.0), r.random_range(-9.0..9.0), r.random_range(-9.0..9.0));
            let mesh = self.st.bato[r.random_range(0..self.st.bato.len())].clone();
            self.st.ilan += 1;
            self.commands.spawn((
                Tipak { v, spin, t: 0.0, life: r.random_range(9.0..22.0), r: size * 0.6, rest: false }, Mesh3d(mesh), MeshMaterial3d(mat.clone()),
                Transform { translation: at, rotation: Quat::from_euler(EulerRot::YXZ, spin.x, spin.y, spin.z), scale: Vec3::splat(size) }, VisibilityRange { start_margin: 0.0..0.0, end_margin: 90.0..110.0, use_aabb: false },
            ));
        }
    }
    /// Ang mga bahaging nawalan ng suporta: kaparehong mesh, pero sila lang ang kita, at bumabagsak.
    fn pabagsakin(&mut self, w: &shared::World, g: u16, list: &[u16], eye: Vec3) {
        let b = &w.gusali[g as usize];
        let o = &w.objects[b.of as usize];
        let base = Transform::from_translation(o.pos).with_rotation(Quat::from_rotation_y(o.rot as f32 * std::f32::consts::FRAC_PI_2));
        let Some(kit) = self.kits.all.get(&format!("i_{}", o.prefab)) else { return };
        let far = o.pos.distance(eye);
        let lod = &kit.lod[if far > 110.0 { kit.lod.len() - 1 } else { 0 }];
        // isang bumabagsak na tipak bawat sulok kapag malaki
        let mid = list.iter().map(|i| b.gitna(*i as usize)).sum::<Vec3>() / list.len() as f32;
        let split = list.len() > 60;
        let mut groups: Vec<Vec<u16>> = vec![vec![]; 4];
        for i in list {
            let c = b.gitna(*i as usize);
            groups[if split { (c.x > mid.x) as usize + 2 * (c.z > mid.z) as usize } else { 0 }].push(*i);
        }
        let mut r = rand::rng();
        for set in groups.into_iter().filter(|s| !s.is_empty()) {
            let mut d = vec![255u8; b.uri.len()];
            for i in &set { d[*i as usize] = 0; }
            let im = self.images.add(image(b.n, d));
            let (lo, hi) = set.iter().map(|i| b.gitna(*i as usize)).fold((Vec3::MAX, Vec3::MIN), |a, c| (a.0.min(c - 0.5), a.1.max(c + 0.5)));
            let m = (lo + hi) * 0.5;
            // hanggang sa natitirang sahig sa ilalim
            let cut = w.floor(m.with_y(lo.y), 0.4, lo.y + 0.1);
            let out = (m - mid).with_y(0.0).normalize_or(Vec3::new(r.random_range(-1.0..1.0), 0.0, r.random_range(-1.0..1.0)).normalize_or(Vec3::X));
            let (wait, tilt) = (r.random_range(0.0..0.22), r.random_range(0.10..0.34));
            let mut lead = true;
            for (mesh, name) in lod {
                let src = self.lib.tinted(name, o.tint);
                let Some(sm) = self.std.get(&src) else { continue };
                let mut mat = gawin(sm, 1.0, 0.0, loob(name), b, im.clone(), true);
                mat.extension.n.w = cut - 0.02;
                let mat = self.mats.add(mat);
                self.commands.spawn((
                    Bagsak { t: -wait, from: base, mid: m, axis: Vec3::Y.cross(out), tilt, drop: hi.y - cut + 0.3, gap: lo.y - cut, mat: mat.clone(), lead, wide: hi - lo, hit: false, puff: 0.0 },
                    Mesh3d(mesh.clone()), MeshMaterial3d(mat), base,
                ));
                lead = false;
            }
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn update(
    mut k: Kagamitan, mut msgs: MessageReader<GameMsg>, isla: Res<Isla>, mut feel: ResMut<Feel>, cam: Query<&GlobalTransform, With<MainCam>>, subok: Option<ResMut<Subok>>,
    pieces: Query<(Entity, &Gusa, Option<&MeshMaterial3d<DumiMat>>, Option<&MeshMaterial3d<StandardMaterial>>, Option<&Butasin>, &Mesh3d, &VisibilityRange, &Reach, Option<&Lightmap>)>, fresh: Query<(), Added<Gusa>>, falling: Query<Entity, Or<(With<Bagsak>, With<Tipak>)>>,
) {
    let w = &isla.0;
    if !k.kits.ready() { return }
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let mut changed = !fresh.is_empty() && !k.st.all.is_empty();
    // gusali, saan tumama, mga tinamaan, mga gumuho
    let mut now: Vec<(u16, Vec3, Vec<u16>, Vec<u16>)> = vec![];
    if let Some(mut s) = subok {
        for (g, at, r) in s.0.drain(..) {
            let a = w.alisin(g as usize, w.abot(g as usize, at, r).into_iter());
            let b = w.alisin(g as usize, w.babagsak(g as usize).into_iter());
            now.push((g, at, a, b));
        }
    }
    for m in msgs.read() {
        match m {
            GameMsg::Net(ServerMsg::Wasak { g, at, tama, guho }) if (*g as usize) < w.gusali.len() => {
                let a = w.alisin(*g as usize, kalas(tama));
                let b = w.alisin(*g as usize, kalas(guho));
                now.push((*g, *at, a, b));
            }
            GameMsg::Net(ServerMsg::MgaWasak(list)) => {
                now.clear();
                w.buo_gusali();
                for (_, b) in k.st.all.drain().collect::<Vec<_>>() {
                    for e in b.piles { k.commands.entity(e).try_despawn(); }
                }
                for e in &falling { k.commands.entity(e).try_despawn(); }
                k.st.ilan = 0;
                for (e, _, _, _, d, ..) in &pieces {
                    let Some(d) = d else { continue };
                    k.commands.entity(d.0).try_despawn();
                    k.commands.entity(e).remove::<Butasin>().insert(Visibility::Inherited);
                }
                for (g, l) in list.iter().filter(|x| (x.0 as usize) < w.gusali.len()) {
                    w.alisin(*g as usize, kalas(l));
                    k.larawan(w, *g);
                }
                changed = true;
            }
            _ => {}
        }
    }
    for (g, at, tama, guho) in now {
        if tama.is_empty() && guho.is_empty() { continue }
        k.larawan(w, g);
        changed = true;
        let b = &w.gusali[g as usize];
        let far = at.distance(eye);
        if far > 700.0 { continue }
        let spots: Vec<Vec3> = tama.iter().map(|i| b.gitna(*i as usize)).collect();
        if far < 160.0 { k.talsik(&spots, Some(at), 10 + tama.len()); }
        k.st.ingay.push((at, (0.45 + tama.len() as f32 * 0.02).min(1.0), 26.0, 1.0 + (tama.len() as f32).sqrt() * 0.25));
        if !guho.is_empty() {
            k.pabagsakin(w, g, &guho, eye);
            let mid = guho.iter().map(|i| b.gitna(*i as usize)).sum::<Vec3>() / guho.len() as f32;
            let big = (guho.len() as f32 / 220.0).min(1.0);
            k.st.ingay.push((mid, 0.7 + 1.1 * big, 40.0 + 60.0 * big, 0.0));
            feel.shake = feel.shake.max((0.75 * big - far / 90.0).clamp(0.0, 0.6));
            if far < 160.0 {
                let s: Vec<Vec3> = guho.iter().map(|i| b.gitna(*i as usize)).collect();
                k.talsik(&s, None, (guho.len() / 4).min(90));
            }
        }
    }
    if changed {
        for (e, g, a, b, d, mesh, range, reach, light) in &pieces {
            if d.is_some() || !k.st.all.contains_key(&g.0) { continue }
            let dati = match (a, b) { (Some(h), _) => Dati::Dumi(h.0.clone()), (_, Some(h)) => Dati::Payak(h.0.clone()), _ => continue };
            let m = k.balat(w, g.0, &dati, g.1);
            // bagong entity, hindi palit ng materyal: kung hindi ay naiiwan ang dating anino
            let mut c = k.commands.spawn((mesh.clone(), MeshMaterial3d(m), Transform::IDENTITY, Visibility::Visible, range.clone(), *reach, ChildOf(e)));
            if let Some(l) = light { c.insert(l.clone()); }
            let c = c.id();
            k.commands.entity(e).insert((Butasin(c), Visibility::Hidden));
        }
    }
}

/// Galaw ng mga gumuguho at mga tipak.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn galaw(
    mut commands: Commands, time: Res<Time>, isla: Res<Isla>, mut st: ResMut<Wasak>, mut mats: ResMut<Assets<WasakMat>>, mut big: Query<(Entity, &mut Bagsak, &mut Transform), Without<Tipak>>, mut bits: Query<(Entity, &mut Tipak, &mut Transform), Without<Bagsak>>,
    mut fx: Fx, mut sfx: Sfx, mut feel: ResMut<Feel>, cam: Query<&GlobalTransform, With<MainCam>>, set: Res<Settings>,
) {
    // HAKBANG: mas mabilis na oras para sa mga larawan
    let dt = time.delta_secs().min(0.05) * crate::knob("HAKBANG", 1.0);
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let mut r = rand::rng();
    for (at, vol, reach, wide) in std::mem::take(&mut st.ingay) {
        sfx.far("guho", vol, at, reach);
        if wide > 0.0 { fx.collapse(at, wide, false); }
    }
    for (e, mut b, mut t) in &mut big {
        b.t += dt;
        if b.t <= 0.0 { continue }
        // bagsak, saka pagdurog: bumabagal pagtama pero tuloy ang lubog
        let free = 0.5 * 8.5 * b.t * b.t;
        let y = if free < b.gap { free } else {
            let at = (2.0 * b.gap.max(0.0) / 8.5).sqrt();
            let v = (8.5 * at).max(2.2);
            b.gap.max(0.0) + v * 0.72 * (b.t - at) + 1.9 * (b.t - at).powi(2)
        };
        if y >= b.drop {
            commands.entity(e).try_despawn();
            mats.remove(&b.mat);
            continue;
        }
        let a = b.tilt * (b.t * b.t * 0.8).min(1.0);
        let q = Quat::from_axis_angle(b.axis.normalize_or(Vec3::X), a);
        let m = Transform::from_translation(b.mid - Vec3::Y * y) * Transform::from_rotation(q) * Transform::from_translation(-b.mid);
        *t = m * b.from;
        if let Some(mut x) = mats.get_mut(&b.mat) { x.extension.back = m.to_matrix().inverse(); }
        if !b.lead { continue }
        let floor = b.mid - Vec3::Y * (b.wide.y * 0.5 + b.gap - 0.4);
        if y >= b.gap && !b.hit {
            b.hit = true;
            let wide = b.wide.with_y(0.0).length() * 0.5;
            fx.collapse(floor, wide, false);
            fx.thud(floor, wide);
            sfx.far("bagsak", 0.8 + (wide * 0.12).min(0.9), floor, 45.0);
            feel.shake = feel.shake.max((0.10 * wide - floor.distance(eye) / 70.0).clamp(0.0, 0.7));
        }
        b.puff -= dt;
        if b.hit && b.puff <= 0.0 && set.fx.guho && floor.distance(eye) < 260.0 {
            b.puff = 0.07;
            let p = floor + Vec3::new(r.random_range(-0.5..0.5) * b.wide.x, r.random_range(0.0..1.4), r.random_range(-0.5..0.5) * b.wide.z);
            let out = (p - floor).with_y(0.0).normalize_or(Vec3::X) * r.random_range(1.0..3.2);
            fx.puff(p, out + Vec3::Y * 0.9, 1.5, 2.6, 3.4, Color::srgba(0.56, 0.51, 0.43, 0.34));
        }
    }
    let w = &isla.0;
    for (e, mut b, mut t) in &mut bits {
        b.t += dt;
        if b.t > b.life {
            // lumulubog bago mawala
            t.translation.y -= dt * 0.25;
            if b.t > b.life + 1.2 {
                commands.entity(e).try_despawn();
                st.ilan = st.ilan.saturating_sub(1);
            }
            continue;
        }
        if b.rest { continue }
        b.v.y -= 9.8 * dt;
        let mut p = t.translation + b.v * dt;
        let low = w.floor(p, 0.04, t.translation.y + 0.15) + b.r;
        if p.y < low {
            p.y = low;
            let fast = b.v.y;
            b.v = Vec3::new(b.v.x * 0.58, -fast * 0.28, b.v.z * 0.58);
            b.spin *= 0.55;
            if fast.abs() < 0.9 { b.rest = true; }
        }
        t.translation = p;
        let s = b.spin * dt;
        t.rotate_local(Quat::from_euler(EulerRot::XYZ, s.x, s.y, s.z));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_marks_only_what_is_gone() {
        let w = shared::World::isla();
        let g = w.gusali.iter().position(|g| w.objects[g.of as usize].prefab == "bahay1").unwrap();
        let full = mask(&w, g);
        assert!(full.data.as_ref().unwrap().iter().all(|v| *v == 255));
        let b = &w.gusali[g];
        let at = Vec3::new(b.min.x + 0.3, b.lo.y + 2.0, (b.min.z + b.max.z) * 0.5);
        let n = w.alisin(g, w.abot(g, at, 2.0).into_iter()).len();
        let zero = mask(&w, g).data.unwrap().iter().filter(|v| **v == 0).count();
        assert!(n > 3 && zero >= n && zero < n * 2, "{n} {zero}");
    }
}
