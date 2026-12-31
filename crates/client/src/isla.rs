//! Ang mundo sa screen: lupa, dagat, mga gusali, puno, damo, zone at eroplano.
use crate::assets::{Library, linear_image};
use crate::bc::{self, Kind};
use crate::session::Session;
use crate::settings::{Quality, Settings};
use crate::view::MainCam;
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::gltf::{Gltf, GltfMesh};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, Lightmap, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension, WgpuFeatures};
use bevy::render::renderer::RenderDevice;
use bevy::shader::ShaderRef;
use rand::{Rng, SeedableRng};
use shared::World;
use shared::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Kopya ng mapa para sa pagguhit; ang sa session ay para sa bangga.
#[derive(Resource, Clone)]
pub struct Isla(pub Arc<World>);
#[allow(clippy::derivable_impls)]
impl Default for Isla {
    fn default() -> Self {
        Isla(Arc::new(World::isla()))
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct LupaExt {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    color: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    normal: Handle<Image>,
    #[texture(103)]
    #[sampler(104)]
    splat: Handle<Image>,
    #[texture(105)]
    macro_: Handle<Image>,
    #[texture(106)]
    shape: Handle<Image>,
    /// x = basa ng ulan, y = mga sanaw na naiwan kahit tuyo na
    #[uniform(107)]
    pub air: Vec4,
    /// Salamin ng tubig: mula mundo papunta sa larawan nito, at (bukas, taas, umuulan)
    #[uniform(108)]
    pub mirror: Mat4,
    #[uniform(109)]
    pub glass: Vec4,
    #[texture(110)]
    #[sampler(111)]
    pub image: Handle<Image>,
}
impl MaterialExtension for LupaExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/lupa.wesl".into()
    }
}
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct DagatExt {
    #[texture(100)]
    #[sampler(101)]
    shape: Handle<Image>,
    #[texture(102)]
    #[sampler(103)]
    wave: Handle<Image>,
    #[uniform(104)]
    pub mirror: Mat4,
    #[uniform(105)]
    pub glass: Vec4,
    #[texture(106)]
    #[sampler(107)]
    pub image: Handle<Image>,
}
impl MaterialExtension for DagatExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/dagat.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
/// x = lakas ng hangin, y = 1 kung damo, z = bilis
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct HanginExt {
    #[uniform(100)]
    pub wind: Vec4,
    /// Tulak ng shockwave ng pagsabog; tingnan ang ganda.rs.
    #[uniform(100)]
    pub blast: Vec4,
    #[uniform(100)]
    pub push: Vec4,
}
impl MaterialExtension for HanginExt {
    fn vertex_shader() -> ShaderRef {
        "shaders/hangin.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/hangin_pre.wesl".into()
    }
}
/// Dumi at kupas ng mga gusali.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct DumiExt {
    #[uniform(100)]
    pub k: Vec4,
}
impl MaterialExtension for DumiExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/dumi.wesl".into()
    }
}
pub type DumiMat = ExtendedMaterial<StandardMaterial, DumiExt>;
pub type LupaMat = ExtendedMaterial<StandardMaterial, LupaExt>;
pub type DagatMat = ExtendedMaterial<StandardMaterial, DagatExt>;
pub type HanginMat = ExtendedMaterial<StandardMaterial, HanginExt>;

pub struct IslaPlugin;
impl Plugin for IslaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MaterialPlugin::<LupaMat>::default(), MaterialPlugin::<DagatMat>::default(), MaterialPlugin::<HanginMat>::default(), MaterialPlugin::<DumiMat>::default(), MaterialPlugin::<crate::gusali::WasakMat>::default()))
            .init_resource::<Isla>()
            .init_resource::<Kits>()
            .init_resource::<Dim>()
            .add_systems(Startup, begin.after(crate::assets::load))
            .add_systems(Update, (textures, kits, build, stream, ranges, grass, zone, plane, indoors));
    }
}

// ---------------------------------------------------------------- pag-load

struct Layers {
    raw: Vec<Handle<Image>>,
    out: Handle<Image>,
    kind: Kind,
}
#[derive(Resource)]
struct Ground {
    layers: Vec<Layers>,
    lupa: Handle<LupaMat>,
    grass: Handle<HanginMat>,
}

/// Mga piraso ng bawat gusali, puno at gamit: bawat LOD ay listahan ng (mesh, material).
pub type Parts = Vec<(Handle<Mesh>, String)>;
#[derive(Default)]
pub struct Kit {
    pub lod: Vec<Parts>,
    light: Option<Handle<Image>>,
}
#[derive(Resource, Default)]
pub struct Kits {
    wait: Vec<(String, Handle<Gltf>, Option<Handle<Image>>)>,
    pub all: HashMap<String, Kit>,
    total: usize,
    pub built: bool,
}
impl Kits {
    pub fn left(&self) -> (usize, usize) {
        (self.wait.len(), self.total)
    }
    pub fn ready(&self) -> bool {
        self.built
    }
}

const CHUNK: usize = 64;
/// Hakbang ng bawat antas ng lupa at kung hanggang saan ito.
const LODS: [(usize, f32); 4] = [(1, 170.0), (2, 380.0), (4, 800.0), (8, 9000.0)];

fn begin(mut commands: Commands, server: Res<AssetServer>, isla: Res<Isla>, mut kits: ResMut<Kits>, mut images: ResMut<Assets<Image>>, mut lupa: ResMut<Assets<LupaMat>>, mut dagat: ResMut<Assets<DagatMat>>, mut hangin: ResMut<Assets<HanginMat>>, mut meshes: ResMut<Assets<Mesh>>, lib: Res<Library>) {
    let w = &isla.0;
    let mut names: Vec<String> = w.objects.iter().map(|o| format!("i_{}", o.prefab)).collect();
    names.sort();
    names.dedup();
    names.extend(PLANTS.iter().map(|p| format!("h_{}", p.0)));
    names.extend(["rocket", "bala81", "mortar_t", "krate0", "krate0_b", "krate1", "krate1_b", "krate_p", "eroplano", "elisi130", "parasyut", "l_bandage", "l_medkit"].map(String::from));
    names.extend((0..5).map(|i| format!("l_ammo{i}")));
    names.extend((1..4).map(|l| format!("vest{l}_tupi")));
    names.extend(shared::LOOKS.iter().flat_map(|k| (1..4).flat_map(move |l| [format!("vest{l}_{}", k.0), format!("helmet{l}_{}", k.0)]).chain([format!("bag_{}", k.0), format!("nakabenda_{}", k.0)])));
    names.extend(WeaponId::ALL.iter().chain([&WeaponId::Remote]).map(|w| format!("{}_lo", w.stats().file)));
    names.extend(["kal50_lo", "drone", "salamin", "kontrol", "rolyo"].map(String::from));
    for n in names {
        let light = n.strip_prefix("i_").map(|p| linear_image(&server, &format!("maps/lm_{p}.png")));
        let g = server.load(format!("models/{n}.glb"));
        kits.wait.push((n, g, light));
    }
    kits.total = kits.wait.len();

    // normal at taas ng lupa bilang texture
    let mut data = Vec::with_capacity(HM * HM * 8);
    for j in 0..HM {
        for i in 0..HM {
            let g = |i: i32, j: i32| w.h[j.clamp(0, HM as i32 - 1) as usize * HM + i.clamp(0, HM as i32 - 1) as usize];
            let (a, b) = (i as i32, j as i32);
            let n = Vec3::new(g(a - 1, b) - g(a + 1, b), 4.0, g(a, b - 1) - g(a, b + 1)).normalize();
            for v in [n.x, n.z, g(a, b), 1.0] {
                data.extend(half(v).to_le_bytes());
            }
        }
    }
    let mut shape = Image::new(Extent3d { width: HM as u32, height: HM as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    shape.sampler = ImageSampler::linear();
    let shape = images.add(shape);
    let raw = |k: &str| (0..8).map(|i| server.load_builder().with_settings(|s: &mut bevy::image::ImageLoaderSettings| s.asset_usage = RenderAssetUsages::MAIN_WORLD).load(format!("terrain/{i}_{k}.jpg"))).collect::<Vec<_>>();
    let (c, n) = (images.reserve_handle(), images.reserve_handle());
    let lupa = lupa.add(LupaMat {
        base: StandardMaterial { perceptual_roughness: 0.95, reflectance: 0.32, ..default() },
        extension: LupaExt { color: c.clone(), normal: n.clone(), splat: linear_image(&server, "terrain/isla_s.png"), macro_: linear_image(&server, "terrain/isla_m.png"), shape: shape.clone(), air: Vec4::ZERO, mirror: Mat4::IDENTITY, glass: Vec4::ZERO, image: default() },
    });
    let dagat = dagat.add(DagatMat {
        base: StandardMaterial { alpha_mode: AlphaMode::Blend, reflectance: 0.38, cull_mode: None, double_sided: true, ..default() },
        extension: DagatExt { shape, wave: lib.wave.clone(), mirror: Mat4::IDENTITY, glass: Vec4::ZERO, image: default() },
    });
    let grass = hangin.add(HanginMat {
        base: StandardMaterial { base_color: Color::linear_rgb(0.80, 0.80, 0.50), base_color_texture: Some(lib.grass.clone()), alpha_mode: AlphaMode::Mask(0.35), perceptual_roughness: 0.75, reflectance: 0.22, cull_mode: None, diffuse_transmission: 0.35, ..default() },
        extension: HanginExt { wind: Vec4::new(0.10, 1.0, 1.0, 0.0), blast: Vec4::ZERO, push: Vec4::ZERO },
    });
    for (cx, cz) in (0..HM / CHUNK).flat_map(|z| (0..HM / CHUNK).map(move |x| (x, z))) {
        let deep = (0..=CHUNK).step_by(4).all(|j| (0..=CHUNK).step_by(4).all(|i| w.h[(cz * CHUNK + j).min(HM - 1) * HM + (cx * CHUNK + i).min(HM - 1)] < -14.0));
        if deep {
            continue;
        }
        let at = Vec3::new((cx * CHUNK) as f32 * HCELL - MAP / 2.0, 0.0, (cz * CHUNK) as f32 * HCELL - MAP / 2.0);
        let mut near = 0.0;
        for (step, far) in LODS {
            let (mesh, aabb) = chunk(w, cx, cz, step);
            let vr = VisibilityRange { start_margin: near..near, end_margin: far..far, use_aabb: true };
            commands.spawn((Mesh3d(meshes.add(mesh)), aabb, MeshMaterial3d(lupa.clone()), Transform::from_translation(at), vr, Land, Visibility::Hidden));
            near = far;
        }
    }
    let sea = Plane3d::new(Vec3::Y, Vec2::splat(40000.0)).mesh().subdivisions(20).build();
    commands.spawn((Mesh3d(meshes.add(sea)), MeshMaterial3d(dagat.clone()), NotShadowCaster, NotShadowReceiver, NoFrustumCulling, Transform::default(), Land, Visibility::Hidden));
    commands.insert_resource(Ground { layers: vec![Layers { raw: raw("c"), out: c, kind: Kind::Color }, Layers { raw: raw("n"), out: n, kind: Kind::Data }], lupa, grass });
}
/// Lupa at dagat: nakatago habang naglo-load para mabilis ang pag-load.
#[derive(Component)]
struct Land;

fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let (s, e, m) = ((b >> 16) & 0x8000, ((b >> 23) & 255) as i32 - 112, b & 0x7f_ffff);
    if e <= 0 { return if e < -10 { s as u16 } else { (s | ((m | 0x80_0000) >> (14 - e))) as u16 } }
    if e >= 31 { return (s | 0x7c00) as u16 }
    (s | (e as u32) << 10 | m >> 13) as u16
}

/// Isang parisukat ng lupa; may palda sa gilid para walang siwang sa pagitan ng mga antas.
fn chunk(w: &World, cx: usize, cz: usize, step: usize) -> (Mesh, Aabb) {
    let n = CHUNK / step;
    let h = |i: usize, j: usize| w.h[(cz * CHUNK + j * step).min(HM - 1) * HM + (cx * CHUNK + i * step).min(HM - 1)];
    let (mut p, mut nn, mut ix) = (vec![], vec![], vec![]);
    let s = step as f32 * HCELL;
    let base = Vec2::new((cx * CHUNK) as f32 * HCELL - MAP / 2.0, (cz * CHUNK) as f32 * HCELL - MAP / 2.0);
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (i as f32 * s, j as f32 * s);
            p.push([x, h(i, j), z]);
            nn.push(w.normal(base.x + x, base.y + z).to_array());
        }
    }
    let id = |i: usize, j: usize| (j * (n + 1) + i) as u32;
    for j in 0..n {
        for i in 0..n {
            // kaparehong dayagonal ng World::height
            ix.extend([id(i, j), id(i + 1, j + 1), id(i + 1, j), id(i, j), id(i, j + 1), id(i + 1, j + 1)]);
        }
    }
    let drop = 0.6 * step as f32;
    let mut skirt = |a: Vec<u32>| {
        let b = p.len() as u32;
        for v in &a {
            let q = p[*v as usize];
            p.push([q[0], q[1] - drop, q[2]]);
            nn.push(nn[*v as usize]);
        }
        for k in 0..a.len() - 1 {
            let (u, v) = (a[k], a[k + 1]);
            let (x, y) = (b + k as u32, b + k as u32 + 1);
            ix.extend([u, v, y, u, y, x]);
        }
    };
    skirt((0..=n).map(|i| id(i, 0)).collect());
    skirt((0..=n).rev().map(|i| id(i, n)).collect());
    skirt((0..=n).rev().map(|j| id(0, j)).collect());
    skirt((0..=n).map(|j| id(n, j)).collect());
    let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v[1]), a.1.max(v[1])));
    let size = n as f32 * s;
    let uv: Vec<[f32; 2]> = p.iter().map(|v| [v[0], v[2]]).collect();
    let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nn).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix));
    (m, Aabb::from_min_max(Vec3::new(0.0, lo, 0.0), Vec3::new(size, hi, size)))
}

/// Pagsamahin ang walong texture ng lupa sa isang array, naka-compress at may mipmaps.
fn textures(g: Option<ResMut<Ground>>, mut images: ResMut<Assets<Image>>, dev: Option<Res<RenderDevice>>, mut lupa: ResMut<Assets<LupaMat>>) {
    let Some(mut g) = g else { return };
    let bcn = dev.is_some_and(|d| d.features().contains(WgpuFeatures::TEXTURE_COMPRESSION_BC));
    let g = &mut *g;
    let before = g.layers.len();
    g.layers.retain(|l| {
        if !l.raw.iter().all(|h| images.contains(h)) {
            return true;
        }
        let mut ims: Vec<Image> = l.raw.iter().filter_map(|h| images.remove(h)).collect();
        std::thread::scope(|s| {
            for im in &mut ims {
                let k = l.kind;
                s.spawn(move || bc::process(im, k, bcn, false));
            }
        });
        let mut out = ims.remove(0);
        let mut data = out.data.take().unwrap_or_default();
        for im in ims {
            data.extend(im.data.unwrap_or_default());
        }
        out.data = Some(data);
        out.texture_descriptor.size.depth_or_array_layers = 8;
        out.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
        out.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, anisotropy_clamp: crate::knob("ANISO", 16.0) as u16, ..default()
        });
        images.insert(&l.out, out).ok();
        false
    });
    if before != 0 && g.layers.is_empty() {
        // gisingin ang material ngayong kumpleto na ang mga larawan
        lupa.get_mut(&g.lupa);
    }
}

fn kits(mut k: ResMut<Kits>, gltfs: Res<Assets<Gltf>>, gm: Res<Assets<GltfMesh>>, mut images: ResMut<Assets<Image>>) {
    if k.wait.is_empty() {
        return;
    }
    let k = &mut *k;
    let all = &mut k.all;
    k.wait.retain(|(name, h, light)| {
        let Some(g) = gltfs.get(h) else { return true };
        if light.as_ref().is_some_and(|l| !images.contains(l)) || g.meshes.iter().any(|m| !gm.contains(m)) {
            return true;
        }
        let mat: HashMap<_, _> = g.named_materials.iter().map(|(n, h)| (h.id(), n.to_string())).collect();
        let parts = |m: &GltfMesh| -> Parts { m.primitives.iter().map(|p| (p.mesh.clone(), p.material.as_ref().and_then(|m| mat.get(&m.id())).cloned().unwrap_or_default())).collect() };
        let get = |n: &str| g.named_meshes.get(n).and_then(|m| gm.get(m)).map(&parts);
        let mut lod: Vec<Parts> = ["lod0", "lod1", "lod2"].iter().filter_map(|n| get(n)).collect();
        if lod.is_empty() {
            lod = vec![g.meshes.iter().filter_map(|m| gm.get(m)).flat_map(&parts).collect()];
        }
        let light = light.as_ref().and_then(|l| images.remove(l)).map(|im| images.add(bc::sky_light(&im)));
        all.insert(name.clone(), Kit { lod, light });
        false
    });
}

// ---------------------------------------------------------------- paglalagay

/// Batayang layo ng isang LOD; ang aktwal ay pinararami ayon sa graphics quality.
#[derive(Component, Clone, Copy)]
pub struct Reach {
    from: f32,
    to: f32,
    fade: f32,
}
fn scale(q: Quality) -> f32 {
    match q {
        Quality::Low => 0.55,
        Quality::Medium => 0.8,
        Quality::High => 1.0,
        Quality::Ultra => 1.45,
    }
}
impl Reach {
    fn range(&self, q: Quality) -> VisibilityRange {
        let k = scale(q) * crate::knob("LOD", 1.0);
        let m = |v: f32| if v <= 0.0 { 0.0..0.0 } else { v * k..v * k * (1.0 + self.fade) };
        VisibilityRange { start_margin: m(self.from), end_margin: m(self.to), use_aabb: false }
    }
}
fn ranges(s: Res<Settings>, mut q: Query<(&Reach, &mut VisibilityRange)>, mut last: Local<Option<Quality>>) {
    if *last == Some(s.quality) {
        return;
    }
    if last.is_some() {
        for (r, mut v) in &mut q {
            *v = r.range(s.quality);
        }
    }
    *last = Some(s.quality);
}

/// Hanggang saan kita ang bawat LOD ng halaman, kapareho ng pagkakasunod ng PLANTS.
pub const PLANT_REACH: [&[f32]; 8] = [&[42.0, 130.0, 1800.0], &[38.0, 125.0, 1800.0], &[42.0, 135.0, 1800.0], &[28.0, 85.0, 520.0], &[36.0, 120.0, 900.0], &[26.0, 80.0, 320.0], &[20.0, 52.0, 170.0], &[34.0, 105.0, 1300.0]];

enum Skin {
    Plain(Handle<StandardMaterial>),
    Wind(Handle<HanginMat>),
    Worn(Handle<DumiMat>),
}
struct Piece {
    mesh: Handle<Mesh>,
    skin: Skin,
    t: Transform,
    r: Reach,
    light: Option<Handle<Image>>,
    /// Numero sa `World::marupok` kung nasisira.
    frail: u16,
    /// Gusaling nawawasak kada parte, kung ganoon.
    gusa: Option<crate::gusali::Gusa>,
    /// Nagbabago ang hugis nito kapag may natumbang poste.
    kable: bool,
}
impl Piece {
    fn spawn(&self, c: &mut Commands, q: Quality, w: &World) -> Entity {
        let mut e = c.spawn((Mesh3d(self.mesh.clone()), self.t, self.r, self.r.range(q)));
        match &self.skin {
            Skin::Plain(m) => e.insert(MeshMaterial3d(m.clone())),
            Skin::Wind(m) => e.insert(MeshMaterial3d(m.clone())),
            Skin::Worn(m) => e.insert(MeshMaterial3d(m.clone())),
        };
        if self.frail != WALA {
            e.insert((crate::sira::Buo(self.frail), if w.is_gone(self.frail) { Visibility::Hidden } else { Visibility::Inherited }));
        }
        if self.kable {
            e.insert(bevy::camera::visibility::NoFrustumCulling);
        }
        if let Some(g) = self.gusa {
            e.insert(g);
        }
        if let Some(l) = &self.light {
            e.insert(Lightmap { image: l.clone(), uv_rect: Rect::new(0.0, 0.0, 1.0, 1.0), bicubic_sampling: false });
        }
        e.id()
    }
}
/// Mga pirasong malapit lang nakikita: nasa mundo lang kapag malapit ang camera, para magaan sa CPU.
const CELL: f32 = 48.0;
/// Pinakamalayong abot ng bawat uri ng selda.
const RINGS: [f32; 4] = [48.0, 90.0, 200.0, 600.0];
#[derive(Default)]
struct Cell {
    pieces: Vec<Piece>,
    live: Vec<Entity>,
    on: bool,
    y: f32,
}
#[derive(Resource, Default)]
struct Stream([HashMap<(i32, i32), Cell>; RINGS.len()]);

fn build(mut commands: Commands, mut kits: ResMut<Kits>, lib: Res<Library>, isla: Res<Isla>, set: Res<Settings>, g: Option<Res<Ground>>, (mut meshes, std, mut dumi): (ResMut<Assets<Mesh>>, Res<Assets<StandardMaterial>>, ResMut<Assets<DumiMat>>), mut land: Query<&mut Visibility, With<Land>>) {
    if kits.built || !kits.wait.is_empty() || lib.loading() || g.is_none_or(|g| !g.layers.is_empty()) {
        return;
    }
    kits.built = true;
    for mut v in &mut land {
        *v = Visibility::Inherited;
    }
    let mut all: Vec<Piece> = vec![];
    let mut aged: HashMap<AssetId<StandardMaterial>, Handle<DumiMat>> = HashMap::new();
    let (mut of_plant, mut of_object) = (HashMap::new(), HashMap::new());
    for (i, m) in isla.0.marupok.iter().enumerate() {
        if m.tibay.tree() { of_plant.insert(m.of, i as u16); } else { of_object.insert(m.of, i as u16); }
    }
    let of_gusali: HashMap<u32, u16> = isla.0.gusali.iter().enumerate().map(|(i, g)| (g.of, i as u16)).collect();
    for (oi, o) in isla.0.objects.iter().enumerate() {
        let Some(k) = kits.all.get(&format!("i_{}", o.prefab)) else { continue };
        let t = Transform::from_translation(o.pos).with_rotation(Quat::from_rotation_y(o.rot as f32 * std::f32::consts::FRAC_PI_2));
        let big = isla.0.boxes_of(&o.prefab);
        // gamit na maliit: hanggang kalagitnaan lang; mga gusali: hanggang dulo ng isla
        let near = (18.0 + big * 5.5).clamp(26.0, 85.0);
        let far = if big > 3.4 { 2600.0 } else { (big * 170.0).clamp(90.0, 480.0) };
        let n = k.lod.len();
        for (l, parts) in k.lod.iter().enumerate() {
            let r = Reach { from: if l == 0 { 0.0 } else { near }, to: if l + 1 == n { far } else { near }, fade: 0.10 };
            for (mesh, mat) in parts {
                let m = lib.tinted(mat, o.tint);
                // lahat ng gusali at gamit na hindi butas o salamin ay may dumi
                let skin = match std.get(&m).filter(|b| matches!(b.alpha_mode, AlphaMode::Opaque) && b.emissive == LinearRgba::BLACK) {
                    Some(base) => Skin::Worn(aged.entry(m.id()).or_insert_with(|| dumi.add(DumiMat { base: base.clone(), extension: DumiExt { k: Vec4::ZERO } })).clone()),
                    None => Skin::Plain(m),
                };
                all.push(Piece { mesh: mesh.clone(), skin, t, r, light: if l == 0 { k.light.clone() } else { None }, frail: of_object.get(&(oi as u32)).copied().unwrap_or(WALA), gusa: of_gusali.get(&(oi as u32)).map(|g| crate::gusali::Gusa(*g, crate::gusali::loob(mat))), kable: false });
            }
        }
    }
    for (pi, p) in isla.0.plants.iter().enumerate() {
        let Some(k) = kits.all.get(&format!("h_{}", PLANTS[p.kind as usize].0)) else { continue };
        let t = Transform { translation: p.pos - Vec3::Y * if (4..6).contains(&p.kind) { 0.12 } else { 0.05 }, rotation: Quat::from_rotation_y(p.yaw), scale: Vec3::splat(p.scale) };
        let reach = PLANT_REACH[p.kind as usize];
        for (l, parts) in k.lod.iter().enumerate() {
            let r = Reach { from: if l == 0 { 0.0 } else { reach[l - 1] }, to: reach[l], fade: 0.12 };
            for (mesh, mat) in parts {
                let skin = if mat == "foliage" && l < 2 { Skin::Wind(lib.leaves.clone()) } else { Skin::Plain(lib.tinted(mat, 0)) };
                all.push(Piece { mesh: mesh.clone(), skin, t, r, light: None, frail: of_plant.get(&(pi as u32)).copied().unwrap_or(WALA), gusa: None, kable: false });
            }
        }
    }
    // mas makapal ang kable sa malayo para hindi maging putol-putol na tuldok
    let mut lines = wires(&isla.0);
    for i in 0..lines.cells.len() {
        for (k, from, to) in [(1.0, 0.0, 70.0), (2.4, 70.0, 230.0)] {
            let mesh = meshes.add(lines.hugis(&isla.0, &lines.cells[i], k));
            all.push(Piece { mesh: mesh.clone(), skin: Skin::Plain(lib.tinted("dark", 0)), t: Transform::from_translation(lines.cells[i].base), r: Reach { from, to, fade: 0.12 }, light: None, frail: WALA, gusa: None, kable: true });
            lines.cells[i].mesh.push((mesh, k));
        }
    }
    commands.insert_resource(lines);
    let total = all.len();
    let (mut stream, mut kept) = (Stream::default(), 0);
    for p in all {
        match RINGS.iter().position(|r| p.r.to <= *r) {
            Some(k) => {
                let at = p.t.translation;
                let c = stream.0[k].entry(((at.x / CELL).floor() as i32, (at.z / CELL).floor() as i32)).or_default();
                c.y = at.y;
                c.pieces.push(p);
            }
            None => {
                kept += 1;
                p.spawn(&mut commands, set.quality, &isla.0);
            }
        }
    }
    commands.insert_resource(stream);
    info!("isla: {total} piraso, {kept} ang laging nasa mundo");
}

/// Idagdag ang mga selda na papalapit sa camera at alisin ang mga naiwan.
fn stream(mut commands: Commands, isla: Res<Isla>, st: Option<ResMut<Stream>>, set: Res<Settings>, cam: Query<&GlobalTransform, With<MainCam>>, photo: Option<Res<crate::demo::Photo>>, mut fresh: Local<bool>) {
    let (Some(mut st), Ok(cam)) = (st, cam.single()) else { return };
    let eye = cam.translation();
    let k = scale(set.quality) * crate::knob("LOD", 1.0);
    // ilan lang bawat frame para walang hinto; lahat sa unang frame
    let mut budget = if photo.is_some() || !*fresh { usize::MAX } else { 500 };
    *fresh = true;
    for (ring, cells) in st.0.iter_mut().enumerate() {
        let r = RINGS[ring] * k * 1.12 + CELL * 0.75;
        for (id, c) in cells.iter_mut() {
            let mid = Vec3::new((id.0 as f32 + 0.5) * CELL, c.y, (id.1 as f32 + 0.5) * CELL);
            let d = mid.distance(eye);
            if c.on && d > r + 26.0 {
                c.on = false;
                for e in c.live.drain(..) {
                    commands.entity(e).despawn();
                }
            } else if !c.on && d < r + 10.0 && budget > 0 {
                c.on = true;
                budget = budget.saturating_sub(c.pieces.len());
                c.live = c.pieces.iter().map(|p| p.spawn(&mut commands, set.quality, &isla.0)).collect();
            }
        }
    }
}

/// Isang dulo ng kable: nakakabit sa poste (puwesto sa `objects`, at saan sa poste), o nakapirme sa dingding ng bahay.
#[derive(Clone, Copy)]
enum Dulo {
    Poste(u32, Vec3),
    Pader(Vec3),
}
#[derive(Clone, Copy)]
struct Hibla {
    a: Dulo,
    b: Dulo,
    /// Haba noong nakatayo pa ang lahat, laylay, at kapal.
    len: f32,
    sag: f32,
    r: f32,
}
/// Mga kable sa loob ng isang 45 m na parisukat, at ang mesh nito sa malapit at sa malayo.
struct Tali {
    base: Vec3,
    list: Vec<Hibla>,
    mesh: Vec<(Handle<Mesh>, f32)>,
}
/// Mga kable ng kuryente at telepono. Kapag may natumbang poste, muling ginuguhit ang mga nakakabit dito.
#[derive(Resource, Default)]
pub struct Kable {
    cells: Vec<Tali>,
    of: HashMap<u32, Vec<usize>>,
    /// Lagay ng mga natumbang poste; None = wala na ang labi nito, kaya wala na rin ang kable.
    now: HashMap<u32, Option<Transform>>,
}

/// Hatiin ang mga kable bawat 45 m.
fn wires(w: &World) -> Kable {
    const ARM: [Vec3; 3] = [Vec3::new(-0.95, 8.3, 0.0), Vec3::new(0.0, 8.95, 0.0), Vec3::new(0.95, 8.3, 0.0)];
    const LOW: [f32; 2] = [6.35, 6.6];
    let spot = |i: u32, v: Vec3| tayo(w, i).transform_point(v);
    let mut runs: Vec<(Vec3, Hibla)> = vec![];
    let mut add = |a: Dulo, b: Dulo, sag: f32, r: f32| {
        let at = |d: Dulo| match d { Dulo::Poste(i, v) => spot(i, v), Dulo::Pader(p) => p };
        runs.push(((at(a) + at(b)) * 0.5, Hibla { a, b, len: at(a).distance(at(b)), sag, r }));
    };
    for (ia, ib, kind) in &w.wires {
        let (Some(a), Some(b)) = (w.objects.get(*ia as usize), w.objects.get(*ib as usize)) else { continue };
        if *kind == 0 {
            // huwag magkrus ang mga kable kung magkaiba ang ikot ng dalawang poste
            let side = (b.pos - a.pos).with_y(0.0).normalize_or(Vec3::X).cross(Vec3::Y);
            let sort = |i: u32| {
                let mut p = ARM;
                if (spot(i, p[2]) - spot(i, p[0])).dot(side) < 0.0 { p.swap(0, 2) }
                p
            };
            for (p, q) in sort(*ia).into_iter().zip(sort(*ib)) {
                add(Dulo::Poste(*ia, p), Dulo::Poste(*ib, q), 0.028, 0.016);
            }
            for (k, y) in LOW.into_iter().enumerate() {
                let v = Vec3::new(0.0, y, 0.0);
                add(Dulo::Poste(*ia, v), Dulo::Poste(*ib, v), 0.036 + 0.012 * k as f32, [0.026, 0.018][k]);
            }
        } else {
            // papunta sa dingding ng bahay
            let from = a.pos + Vec3::Y * 6.5;
            let to = b.pos + Vec3::Y * 3.0;
            let d = to - from;
            let len = d.length();
            let hit = w.raycast(from, d / len, len, false).map_or(to, |h| from + d / len * h.t);
            add(Dulo::Poste(*ia, Vec3::Y * 6.5), Dulo::Pader(hit), 0.045, 0.014);
        }
    }
    let mut cells: HashMap<(i32, i32), Vec<Hibla>> = HashMap::new();
    for (m, h) in runs {
        cells.entry(((m.x / 45.0).floor() as i32, (m.z / 45.0).floor() as i32)).or_default().push(h);
    }
    let mut k = Kable::default();
    for ((cx, cz), list) in cells {
        let i = k.cells.len();
        for d in list.iter().flat_map(|h| [h.a, h.b]) {
            if let Dulo::Poste(p, _) = d {
                let v = k.of.entry(p).or_default();
                if !v.contains(&i) { v.push(i); }
            }
        }
        k.cells.push(Tali { base: Vec3::new((cx as f32 + 0.5) * 45.0, 8.0, (cz as f32 + 0.5) * 45.0), list, mesh: vec![] });
    }
    k
}
/// Nakatayong lagay ng bagay na ito.
fn tayo(w: &World, i: u32) -> Transform {
    let o = &w.objects[i as usize];
    Transform::from_translation(o.pos).with_rotation(Quat::from_rotation_y(o.rot as f32 * std::f32::consts::FRAC_PI_2))
}
impl Kable {
    fn hugis(&self, w: &World, c: &Tali, thick: f32) -> Mesh {
        let base = c.base;
        let (mut p, mut n, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
        let at = |d: Dulo| match d {
            Dulo::Poste(i, v) => match self.now.get(&i) { Some(t) => t.map(|t| t.transform_point(v)), None => Some(tayo(w, i).transform_point(v)) },
            Dulo::Pader(p) => Some(p),
        };
        let bagsak = |d: Dulo| matches!(d, Dulo::Poste(i, _) if self.now.contains_key(&i));
        for h in &c.list {
            let (Some(a), Some(b)) = (at(h.a), at(h.b)) else { continue };
            let r = h.r * thick;
            let len = a.distance(b);
            let down = bagsak(h.a) || bagsak(h.b);
            let seg = ((len / 4.0) as usize).clamp(4, 12) * if down { 2 } else { 1 };
            let side = (b - a).with_y(0.0).normalize_or(Vec3::X).cross(Vec3::Y);
            // lumuluwag ang kable kapag naglapit ang mga dulo nito
            let sag = h.sag * len * 0.5 + (0.375 * len * (h.len - len).max(0.0)).sqrt();
            for s in 0..=seg {
                let t = s as f32 / seg as f32;
                let mut c = a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
                if down { c.y = c.y.max(w.height(c.x, c.z) + r + 0.02); }
                let i = p.len() as u32;
                for k in 0..3 {
                    let (sn, cs) = (k as f32 * std::f32::consts::TAU / 3.0).sin_cos();
                    let d = side * cs + Vec3::Y * sn;
                    p.push((c + d * r - base).to_array());
                    n.push(d.to_array());
                    uv.push([t, 0.0]);
                }
                if s < seg {
                    for k in 0..3 {
                        let (x, y) = (i + k, i + (k + 1) % 3);
                        ix.extend([x, y, x + 3, y, y + 3, x + 3]);
                    }
                }
            }
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix))
    }
}
/// Isunod ang mga kable sa mga posteng natutumba, at ibalik kapag buo na ulit ang mga ito.
pub fn kable(k: Option<ResMut<Kable>>, isla: Res<Isla>, q: Query<(&crate::sira::Tumba, &Transform)>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(mut k) = k else { return };
    let w = &isla.0;
    let mut now: HashMap<u32, Option<Transform>> = w.marupok.iter().enumerate().filter(|(i, m)| m.tibay == Tibay::Poste && w.is_gone(*i as u16)).map(|(_, m)| (m.of, None)).collect();
    for (f, t) in &q {
        if let Some(i) = f.poste { now.insert(i, Some(*t)); }
    }
    if now == k.now {
        return;
    }
    let mut redo: Vec<usize> = now.keys().chain(k.now.keys()).filter(|i| now.get(*i) != k.now.get(*i)).filter_map(|i| k.of.get(i)).flatten().copied().collect();
    redo.sort();
    redo.dedup();
    k.now = now;
    for i in redo {
        let c = &k.cells[i];
        for (h, thick) in &c.mesh {
            meshes.insert(h.id(), k.hugis(w, c, *thick)).ok();
        }
    }
}

// ---------------------------------------------------------------- damo

const TILE: f32 = 8.0;
#[derive(Component)]
struct Patch;

/// Damong itinatanim sa paligid lang ng camera, isang mesh bawat 8 m na parisukat.
fn grass(mut commands: Commands, isla: Res<Isla>, g: Option<Res<Ground>>, kits: Res<Kits>, set: Res<Settings>, cam: Query<&GlobalTransform, With<MainCam>>, mut live: Local<HashMap<(i32, i32), Option<Entity>>>, mut meshes: ResMut<Assets<Mesh>>, mut splat: Local<Option<Vec<u8>>>, mut was: Local<Option<Quality>>) {
    let (Some(g), Ok(cam)) = (g, cam.single()) else { return };
    if !kits.built {
        return;
    }
    if *was != Some(set.quality) {
        for e in live.drain().filter_map(|x| x.1) {
            commands.entity(e).despawn();
        }
        *was = Some(set.quality);
    }
    let r = match set.quality {
        Quality::Low => return,
        Quality::Medium => 34.0,
        Quality::High => 48.0,
        Quality::Ultra => 72.0,
    };
    let splat = splat.get_or_insert_with(|| splat_map(&isla.0));
    let eye = cam.translation();
    let high = eye.y - isla.0.height(eye.x, eye.z) > 60.0;
    let id = |v: f32| (v / TILE).floor() as i32;
    let far = |k: (i32, i32)| Vec2::new((k.0 as f32 + 0.5) * TILE - eye.x, (k.1 as f32 + 0.5) * TILE - eye.z).length();
    live.retain(|k, e| {
        let keep = !high && far(*k) < r + 10.0;
        if !keep && let Some(e) = e {
            commands.entity(*e).despawn();
        }
        keep
    });
    if high {
        return;
    }
    let n = (r / TILE) as i32 + 1;
    let (cx, cz) = (id(eye.x), id(eye.z));
    let mut todo: Vec<(i32, i32)> = (-n..=n).flat_map(|z| (-n..=n).map(move |x| (cx + x, cz + z))).filter(|k| far(*k) < r && !live.contains_key(k)).collect();
    todo.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
    // ilan lang bawat frame para walang hinto habang tumatakbo; lahat sa unang pagkakataon
    let limit = if live.is_empty() { 999 } else { 4 };
    for k in todo.into_iter().take(limit) {
        let e = patch(&isla.0, splat, k).map(|m| {
            let at = Vec3::new(k.0 as f32 * TILE, 0.0, k.1 as f32 * TILE);
            commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(g.grass.clone()), Transform::from_translation(at), NotShadowCaster, Patch, VisibilityRange { start_margin: 0.0..0.0, end_margin: r * 0.82..r * 1.02, use_aabb: true })).id()
        });
        live.insert(k, e);
    }
}
/// Gaano karaming damo ang tumutubo sa bawat 2 m (0-255), hango sa isla_s.png at sa mga gusali.
fn splat_map(w: &World) -> Vec<u8> {
    let png = include_bytes!("../../../assets/terrain/isla_s.png");
    let im = Image::from_buffer(png, bevy::image::ImageType::Extension("png"), Default::default(), false, ImageSampler::Default, RenderAssetUsages::MAIN_WORLD).expect("isla_s.png");
    let d = im.data.unwrap();
    let mut out: Vec<u8> = d.chunks_exact(4).map(|p| {
        let road = (p[0] as f32 / 255.0 > 0.55) || (p[1] as f32 / 255.0 > 0.62);
        // pinakamababang bit = palayan
        if road { 0 } else { (255.0 - p[2] as f32 * 0.45) as u8 & 0xFE | (p[3] > 110) as u8 }
    }).collect();
    for b in &w.boxes {
        // walang damo sa loob ng bahay
        if b.max.x - b.min.x > 1.2 && b.max.z - b.min.z > 1.2 {
            let g = |v: f32| (((v + MAP / 2.0) / HCELL).round() as i32).clamp(0, HM as i32 - 1) as usize;
            for z in g(b.min.z)..=g(b.max.z) {
                for x in g(b.min.x)..=g(b.max.x) {
                    out[z * HM + x] = 0;
                }
            }
        }
    }
    out
}
fn patch(w: &World, splat: &[u8], k: (i32, i32)) -> Option<Mesh> {
    let mut rng = rand::rngs::SmallRng::seed_from_u64(((k.0 as u64) << 32) ^ (k.1 as u32 as u64) ^ 0x51AD);
    let (ox, oz) = (k.0 as f32 * TILE, k.1 as f32 * TILE);
    let (mut p, mut n, mut uv, mut c, mut ix) = (vec![], vec![], vec![], vec![], vec![]);
    for _ in 0..230 {
        let (x, z) = (rng.random_range(0.0..TILE), rng.random_range(0.0..TILE));
        let i0 = ((oz + z + MAP / 2.0) / HCELL) as usize * HM + ((ox + x + MAP / 2.0) / HCELL) as usize;
        let rice = splat.get(i0).is_some_and(|s| s & 1 == 1);
        // ang palay ay nakahanay
        let (x, z) = if rice { ((x / 0.42).floor() * 0.42 + 0.1, (z / 0.42).floor() * 0.42 + rng.random_range(0.0..0.1)) } else { (x, z) };
        let (gx, gz) = (ox + x, oz + z);
        let y = w.height(gx, gz);
        let i = ((gz + MAP / 2.0) / HCELL) as usize * HM + ((gx + MAP / 2.0) / HCELL) as usize;
        let d = splat.get(i).copied().unwrap_or(0) as f32 / 255.0;
        let nor = w.normal(gx, gz);
        // kumpol-kumpol, hindi pantay
        let clump = ((gx * 0.31).sin() * (gz * 0.27).cos() + (gx * 0.083 + gz * 0.11).sin()) * 0.25 + 0.62;
        if y < 1.9 || nor.y < 0.80 || d == 0.0 || (!rice && rng.random::<f32>() > d * clump) {
            continue;
        }
        let dry = ((gx * 0.017).sin() * (gz * 0.021).cos() * 0.5 + 0.5 + (y - 60.0).max(0.0) * 0.006 + (1.0 - nor.y) * 1.5).clamp(0.0, 1.0);
        let kind = if rice { 0 } else if rng.random::<f32>() < dry * 0.75 { 2 + rng.random_bool(0.3) as u32 } else { rng.random_bool(0.55) as u32 };
        let h = rng.random_range(0.26..0.60) * if kind == 1 { 0.75 } else { 1.0 };
        let wd = h * rng.random_range(1.0..1.35);
        let a: f32 = rng.random_range(0.0..std::f32::consts::PI);
        let shade = rng.random_range(0.78..1.12) * if rice { 1.25 } else { 1.0 };
        for q in 0..2 {
            let a = a + q as f32 * 1.4;
            let (dx, dz) = (a.cos() * wd * 0.5, a.sin() * wd * 0.5);
            let b = p.len() as u32;
            let (u0, u1) = (kind as f32 * 0.25 + 0.004, kind as f32 * 0.25 + 0.246);
            for (sx, top) in [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (qx, qz) = (x + dx * sx, z + dz * sx);
                let gy = w.height(ox + qx, oz + qz) - 0.03;
                p.push([qx, gy + top * h, qz]);
                n.push([nor.x, nor.y, nor.z]);
                uv.push([if sx < 0.0 { u0 } else { u1 }, 1.0 - top]);
                let s = shade * if top > 0.0 { 1.0 } else { 0.72 };
                c.push([s, s, s * 0.95, 1.0]);
            }
            ix.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
    (!p.is_empty()).then(|| {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, c).with_inserted_indices(Indices::U32(ix))
    })
}

// ---------------------------------------------------------------- zone at eroplano

#[derive(Component)]
struct Wall;
fn zone(mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut q: Query<(&mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), With<Wall>>, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>) {
    if q.is_empty() {
        let mut m = Cylinder::new(1.0, 1.0).mesh().resolution(160).segments(8).without_caps().build();
        // unti-unting naglalaho pataas, para walang guhit sa langit
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) {
            let c: Vec<[f32; 4]> = p.iter().map(|v| [1.0, 1.0, 1.0, 1.25 * (0.5 - v[1]).clamp(0.0, 1.0).powf(1.4)]).collect();
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
        }
        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = m.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
            uv.iter_mut().for_each(|v| *v = [v[0] * 160.0, v[1] * 14.0]);
        }
        let mat = mats.add(StandardMaterial { base_color: Color::LinearRgba(LinearRgba::new(0.30, 0.62, 1.4, 0.55)), base_color_texture: Some(lib.zone.clone()), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, double_sided: true, fog_enabled: false, ..default() });
        commands.spawn((Wall, Mesh3d(meshes.add(m)), MeshMaterial3d(mat), NotShadowCaster, NotShadowReceiver, NoFrustumCulling, Transform::default(), Visibility::Hidden));
        return;
    }
    let Ok((mut t, mut v, mat)) = q.single_mut() else { return };
    let z = session.as_ref().filter(|s| s.zone.stage > 0).map(|s| s.zone.now(s.now()));
    v.set_if_neq(if z.is_some() { Visibility::Visible } else { Visibility::Hidden });
    if let Some((c, r)) = z {
        let r = r.max(0.2);
        *t = Transform { translation: Vec3::new(c.x, 160.0, c.y), rotation: Quat::IDENTITY, scale: Vec3::new(r, 360.0, r) };
        // mas malinaw kapag malapit
        let d = cam.single().map_or(999.0, |g| (Vec2::new(g.translation().x, g.translation().z).distance(c) - r).abs());
        if let Some(mut m) = mats.get_mut(mat) {
            let a = 0.30 + 0.45 * (-d / 60.0).exp() + 0.03 * (time.elapsed_secs() * 1.3).sin();
            m.base_color = Color::LinearRgba(LinearRgba::new(0.30, 0.62, 1.4, a));
            m.uv_transform = bevy::math::Affine2::from_translation(Vec2::new(0.0, time.elapsed_secs() * 0.035));
        }
    }
}

#[derive(Component)]
pub struct Plane;
/// Umiikot na elisi ng C-130.
#[derive(Component)]
struct Elisi(f32);
/// Mga makina: layo sa gitna, taas, at pasulong (tools/blender/gamit.py).
const MAKINA: [(f32, f32); 2] = [(5.0, 1.98), (10.1, 2.10)];
fn plane(mut commands: Commands, session: Option<Res<Session>>, kits: Res<Kits>, lib: Res<Library>, mut q: Query<(Entity, &mut Transform, &mut Visibility), With<Plane>>, mut props: Query<(&Elisi, &mut Transform), Without<Plane>>, time: Res<Time>, mut meshes: ResMut<Assets<Mesh>>) {
    if !kits.built {
        return;
    }
    if q.is_empty() {
        let e = commands.spawn((Plane, Transform::default(), Visibility::Hidden)).id();
        spawn_parts(&mut commands, &lib, &kits, "eroplano", e, 0);
        let disc = meshes.add(Rectangle::new(4.12, 4.12));
        for (k, x) in MAKINA.iter().flat_map(|(x, y)| [(-x, *y), (*x, *y)]).enumerate() {
            let hub = commands.spawn((Elisi(k as f32), Transform::from_xyz(x.0, x.1, -7.55), Visibility::Inherited, ChildOf(e))).id();
            spawn_parts(&mut commands, &lib, &kits, "elisi130", hub, 0);
            // malabong bilog ng mabilis na ikot
            commands.spawn((Mesh3d(disc.clone()), MeshMaterial3d(lib.tinted("elisi_d", 0)), NotShadowCaster, Transform::from_xyz(0.0, 0.0, -0.22), ChildOf(hub)));
        }
        return;
    }
    let Ok((_, mut t, mut v)) = q.single_mut() else { return };
    let p = session.as_ref().and_then(|s| s.plane_now());
    v.set_if_neq(if p.is_some() { Visibility::Visible } else { Visibility::Hidden });
    if p.is_some() {
        for (k, mut t) in &mut props {
            // iba-iba nang kaunti ang bilis ng bawat makina
            t.rotation = Quat::from_rotation_z(-(time.elapsed_secs_wrapped() * (31.0 + k.0 * 0.35) + k.0) % std::f32::consts::TAU);
        }
    }
    if let Some((at, dir)) = p {
        *t = Transform::from_translation(at + Vec3::Y * 1.5).looking_to(dir, Vec3::Y);
    }
}

/// Ilagay ang lahat ng piraso ng isang modelo sa ilalim ng entity.
pub fn spawn_parts(commands: &mut Commands, lib: &Library, kits: &Kits, name: &str, under: Entity, tint: u8) {
    let Some(k) = kits.all.get(name) else { return };
    for (m, mat) in &k.lod[0] {
        commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(lib.tinted(mat, tint)), Transform::default(), ChildOf(under)));
    }
}

// ---------------------------------------------------------------- dilim sa loob ng bahay

/// Nasa loob ba ng bahay ang camera? Dinadahan-dahan ng view::adapt ang pagliwanag.
#[derive(Resource, Default)]
pub struct Dim(pub bool);
#[derive(Component)]
struct Room(usize);
/// Malamlam na liwanag ng langit sa loob ng mga gusaling malapit, para hindi kumikinang ang mga tao at baril sa dilim.
fn indoors(mut commands: Commands, isla: Res<Isla>, kits: Res<Kits>, cam: Query<(&GlobalTransform, &EnvironmentMapLight), (With<MainCam>, Without<Room>)>, mut q: Query<(&mut Room, &mut Transform)>, mut rooms: Local<Vec<(Vec3, Vec3)>>, mut dim: ResMut<Dim>, time: Res<Time>, mut wait: Local<f32>) {
    let Ok((g, env)) = cam.single() else { return };
    if !kits.built {
        return;
    }
    if q.is_empty() {
        for i in 0..6 {
            commands.spawn((Room(i), bevy::light::LightProbe::default(), EnvironmentMapLight { intensity: env.intensity * 0.22, affects_lightmapped_mesh_diffuse: false, ..env.clone() }, Transform::from_xyz(0.0, -900.0, 0.0)));
        }
        return;
    }
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.25;
    *rooms = isla.0.mga_silid();
    let eye = g.translation();
    dim.0 = rooms.iter().any(|(c, s)| {
        let d = (eye - *c).abs();
        d.x < s.x * 0.5 && d.y < s.y * 0.5 && d.z < s.z * 0.5
    });
    let mut near: Vec<usize> = (0..rooms.len()).collect();
    near.sort_by(|a, b| rooms[*a].0.distance_squared(eye).total_cmp(&rooms[*b].0.distance_squared(eye)));
    let keep: HashSet<usize> = near.into_iter().take(6).collect();
    let have: HashSet<usize> = q.iter().map(|r| r.0.0).filter(|i| keep.contains(i)).collect();
    let mut new = keep.into_iter().filter(|i| !have.contains(i));
    for (mut r, mut t) in &mut q {
        if !have.contains(&r.0) || t.translation.y < -800.0 {
            if !have.contains(&r.0) {
                let Some(i) = new.next() else { continue };
                r.0 = i;
            }
            let (c, s) = rooms[r.0];
            *t = Transform { translation: c, rotation: Quat::IDENTITY, scale: s };
        }
    }
}
