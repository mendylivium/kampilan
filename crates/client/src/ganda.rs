//! Mga dagdag sa ganda ng larawan, bawat isa ay may sariling ON/OFF sa Settings:
//! soft shadows, ambient occlusion, subsurface scattering, planar reflection, GPU particles, volumetric light,
//! motion blur at color grade.
use crate::assets::Sun;
use crate::isla::{DagatMat, Isla, LupaMat};
use crate::panahon::Panahon;
use crate::settings::{Effects, Quality, Settings};
use crate::view::MainCam;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::camera::{Exposure, Hdr, RenderTarget};
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::tonemapping::{Tonemapping, tonemapping};
use bevy::anti_alias::contrast_adaptive_sharpening::cas;
use bevy::anti_alias::fxaa::fxaa;
use bevy::anti_alias::smaa::smaa;
use bevy::core_pipeline::Core3dSystems;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::light::{FogVolume, NotShadowCaster, NotShadowReceiver, Skybox, VolumetricFog, VolumetricLight};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ContactShadows, ExtendedMaterial, MaterialExtension, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel};
use bevy::post_process::motion_blur::MotionBlur;
use bevy::prelude::*;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::{AsBindGroup, ShaderType, TextureFormat};
use bevy::shader::ShaderRef;
use rand::{Rng, SeedableRng};
use shared::net::Sky;

/// Mga bagay na nasa kamay sa unang-taong view: hindi lumalabas sa salamin ng tubig.
pub const HAND_LAYER: usize = 3;

// ---------------------------------------------------------------- balat

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct BalatExt {
    #[uniform(100)]
    pub k: Vec4,
}
impl MaterialExtension for BalatExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/balat.wesl".into()
    }
}
pub type BalatMat = ExtendedMaterial<StandardMaterial, BalatExt>;

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct BuhokExt {
    #[uniform(100)]
    pub k: Vec4,
}
impl MaterialExtension for BuhokExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/buhok.wesl".into()
    }
}
pub type BuhokMat = ExtendedMaterial<StandardMaterial, BuhokExt>;

// ---------------------------------------------------------------- huling kulay

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct Kulay {
    hi: Vec4,
    lo: Vec4,
    k: Vec4,
    t: Vec4,
}
impl FullscreenMaterial for Kulay {
    fn fragment_shader() -> ShaderRef {
        "shaders/kulay.wesl".into()
    }
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        if luma() {
            return system.in_set(Core3dSystems::PostProcess).after(tonemapping);
        }
        system.in_set(Core3dSystems::PostProcess).in_set(Pasa::Kulay).after(tonemapping).after(smaa).after(fxaa).after(cas)
    }
}
/// Ang mga pasa sa buong screen ay nagpapalitan ng iisang pares ng larawan (`post_process_write`), pero hindi ito alam ng Bevy:
/// kapag walang tiyak na pagkakasunod ang dalawa, sabay silang tatakbo at minsan ay lumang larawan ang mababasa. Iyon ang kurap
/// ng screen mula Medium pataas. Kaya BAWAT bagong pasa ay dapat may `.after` o `.before` sa lahat ng iba.
/// Kaayusan: MainPass, Linis, Alon, (motion blur, bloom, tonemapping, smaa, cas ng Bevy), Kulay, Tanaw.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pasa {
    Linis,
    Alon,
    Kulay,
}
/// Pansubok: ang dating kaayusan na kumukurap.
pub fn luma() -> bool {
    std::env::var("KMP_LUMA").is_ok()
}
fn kulay(s: Sky) -> Kulay {
    let v = |a: [f32; 4]| Vec4::from(a);
    match s {
        // golden hour: amber na liwanag, asul-berdeng anino
        Sky::Araw => Kulay { hi: v([1.10, 0.985, 0.80, 0.75]), lo: v([0.84, 0.98, 1.16, 0.65]), k: v([1.08, 0.18, 0.28, 0.014]), t: Vec4::ZERO },
        Sky::Hamog => Kulay { hi: v([1.07, 0.99, 0.86, 0.6]), lo: v([0.90, 1.0, 1.08, 0.5]), k: v([0.98, 0.16, 0.34, 0.011]), t: Vec4::ZERO },
        Sky::Kulimlim => Kulay { hi: v([1.0, 1.0, 0.98, 0.4]), lo: v([0.90, 1.0, 1.10, 0.6]), k: v([0.94, 0.20, 0.36, 0.011]), t: Vec4::ZERO },
        Sky::Ulan => Kulay { hi: v([0.97, 1.0, 1.02, 0.5]), lo: v([0.86, 1.0, 1.14, 0.7]), k: v([0.92, 0.18, 0.32, 0.012]), t: Vec4::ZERO },
    }
}

// ---------------------------------------------------------------- bantay sa sirang pixel

/// Bago ang motion blur at bloom: isang NaN o walang hanggang pixel lang ay ikakalat ng bloom sa buong screen,
/// kaya kumukurap ito. Dito pinapalitan ang mga ganoong pixel.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct Linis {
    /// x = pinakamataas na liwanag, y = 1 para ipakita ang mga sira (test)
    k: Vec4,
}
impl FullscreenMaterial for Linis {
    fn fragment_shader() -> ShaderRef {
        "shaders/linis.wesl".into()
    }
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        if luma() {
            return system.in_set(Core3dSystems::EarlyPostProcess);
        }
        system.in_set(Core3dSystems::EarlyPostProcess).in_set(Pasa::Linis).after(Core3dSystems::MainPass).before(Core3dSystems::PostProcess)
    }
}

// ---------------------------------------------------------------- shockwave

use crate::shockwave::Alon;
/// Layo ng alon makalipas ang `t` segundo. Mas mabagal kaysa sa tunay na tunog para makita ng mata.
fn layo(t: f32, z: f32) -> f32 {
    0.8 * z + 62.0 * t - 24.0 * t * t.min(1.0)
}
/// Ibigay sa shader ng screen at ng mga damo ang mga kasalukuyang alon.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn alon(
    mut commands: Commands, s: Res<Settings>, time: Res<Time>, q: Query<&crate::fx::Sabog>, cam: Query<(Entity, &GlobalTransform, &Projection, Has<Alon>), With<MainCam>>, mut plants: ResMut<Assets<crate::isla::HanginMat>>,
    (mut warm, mut pushed): (Local<f32>, Local<bool>),
) {
    let Ok((e, c, p, has)) = cam.single() else { return };
    let mut list: Vec<_> = if s.fx.shock { q.iter().filter(|b| b.t < 2.4 && b.at.distance(c.translation()) < 260.0).collect() } else { vec![] };
    list.sort_by(|a, b| (a.at.distance(c.translation()) + a.t * 60.0).total_cmp(&(b.at.distance(c.translation()) + b.t * 60.0)));
    // mga damo at dahon: ang pinakamalapit lang
    let near = list.iter().find(|b| b.t < 1.9);
    if near.is_some() || *pushed {
        *pushed = near.is_some();
        let (blast, push) = near.map_or((Vec4::ZERO, Vec4::ZERO), |b| (b.at.extend(layo(b.t, b.z) + b.t * 12.0), Vec4::new(0.95 * b.z.min(1.6) * (1.0 - b.t / 1.9), 3.5, b.t, 0.0)));
        for m in plants.iter_mut() {
            (m.1.extension.blast, m.1.extension.push) = (blast, push);
        }
    }
    if !s.fx.shock {
        *warm = 0.0;
        if has { commands.entity(e).remove::<Alon>(); }
        return;
    }
    // sa simula ay nakakabit muna, para ma-compile ang shader bago ang unang pagsabog
    if *warm < 3.0 && compiling() == 0 {
        *warm += time.delta_secs().min(0.1);
    }
    list.truncate(4);
    if list.is_empty() && *warm >= 3.0 {
        if has { commands.entity(e).remove::<Alon>(); }
        return;
    }
    let (eye, tan, wide) = (c.translation(), match p { Projection::Perspective(p) => (p.fov * 0.5).tan(), _ => 0.6 }, match p { Projection::Perspective(p) => p.aspect_ratio, _ => 1.78 });
    let mut a = Alon { eye: eye.extend(list.len() as f32), right: (c.right() * tan * wide).extend(0.0), up: (c.up() * tan).extend(match p { Projection::Perspective(p) => p.near, _ => 0.03 }), fwd: c.forward().extend(time.elapsed_secs_wrapped() % 600.0), ..default() };
    for (i, b) in list.iter().enumerate() {
        let r = layo(b.t, b.z);
        let fade = (1.0 - b.t / 0.75).clamp(0.0, 1.0);
        a.at[i] = b.at.extend(r);
        a.k[i] = Vec4::new(0.62 * b.z * fade * (-r / (16.0 * b.z)).exp() * crate::knob("ALON", 1.0), 0.45 + 0.045 * r, b.heat * (b.t * 3.0 - 0.3).clamp(0.0, 1.0) * (1.0 - b.t / 2.4).max(0.0), b.z);
    }
    commands.entity(e).insert(a);
}

// ---------------------------------------------------------------- GPU particles

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct ButilMat {
    #[uniform(0)]
    at: Vec4,
    #[uniform(0)]
    dir: Vec4,
    #[uniform(0)]
    p: Vec4,
    #[uniform(0)]
    color: Vec4,
    #[uniform(0)]
    q: Vec4,
    #[texture(1)]
    #[sampler(2)]
    tex: Handle<Image>,
    /// Alin ang iguguhit sa ibabaw kapag magkakasama sa iisang pagsabog.
    una: f32,
}
impl Material for ButilMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/butil.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/butil.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn depth_bias(&self) -> f32 {
        self.una
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
/// Uri ng buga; kapareho ng pagkakasunod sa butil.wesl.
#[derive(Clone, Copy, PartialEq)]
pub enum Uri {
    Kislap,
    Tipak,
    Usok,
    Apoy,
    Singsing,
    Lutang,
    /// Bola ng apoy at usok: `size` = lapad ng larawan, `spread` = bilis ng oras, `gravity` = init, `wide` = lapit sa camera.
    Bola,
    /// Usok na bakas ng mga lumilipad na tipak.
    Bakas,
}
/// Isang buga ng particles.
#[derive(Clone, Copy)]
pub struct Buga {
    pub uri: Uri,
    pub count: usize,
    pub at: Vec3,
    pub dir: Vec3,
    pub speed: f32,
    /// 0 = tuwid, 1 pataas = lahat ng direksyon.
    pub spread: f32,
    pub size: f32,
    pub life: f32,
    pub gravity: f32,
    pub color: Vec4,
    pub floor: f32,
    /// Lawak ng pinagmulan.
    pub wide: f32,
}
/// Mga handa nang mesh: parehong random na binhi, iba-iba ang dami.
#[derive(Resource)]
pub struct Butil {
    meshes: Vec<(usize, Handle<Mesh>)>,
}
impl Butil {
    /// Mga piraso para sa isang bagong entity.
    pub fn make(&self, mats: &mut Assets<ButilMat>, lib: &crate::assets::Library, b: Buga, now: f32) -> impl Bundle + use<> {
        let want = if b.uri == Uri::Bola { 1 } else { b.count };
        let mesh = self.meshes.iter().find(|m| m.0 >= want).unwrap_or(self.meshes.last().unwrap()).1.clone();
        let seed = rand::rng().random_range(0.0..90.0f32);
        let tex = match b.uri { Uri::Apoy => lib.flame.clone(), Uri::Bola => lib.sabog[(b.count - 1).min(1)].clone(), _ => lib.smoke.clone() };
        let una = match b.uri { Uri::Singsing => -0.6, Uri::Bakas => -0.3, Uri::Usok => -0.1, Uri::Bola => 0.1, Uri::Apoy => 0.3, Uri::Tipak => 0.5, _ => 0.7 };
        let m = mats.add(ButilMat {
            at: b.at.extend(now), dir: b.dir.normalize_or(Vec3::Y).extend(b.speed), p: Vec4::new(b.uri as u8 as f32, b.size, b.life, b.gravity), color: b.color,
            q: Vec4::new(b.floor, b.spread, seed, b.wide), tex, una,
        });
        (Mesh3d(mesh), MeshMaterial3d(m), NotShadowCaster, NotShadowReceiver, NoFrustumCulling, Transform::from_translation(b.at))
    }
}

/// Alikabok sa hangin na kumikislap sa araw.
#[derive(Component)]
struct Lutang;

// ---------------------------------------------------------------- salamin ng tubig

#[derive(Component)]
struct SalaminCam;
#[derive(Resource)]
struct Salamin {
    image: Handle<Image>,
    size: UVec2,
    /// Taas ng ibabaw na pinagsasalaminan ngayon.
    plane: f32,
}

#[derive(Component)]
struct Hamog;

/// Kapag tinanggihan ng GPU o driver ang isang epekto: isulat ang dahilan sa crash.txt, isara ang mga epekto at lumabas.
/// Sa susunod na bukas ay tatakbo ang laro nang wala ang mga ito.
fn refused(e: &bevy::render::error_handler::RenderError, main: &mut World, _: &mut World) -> bevy::render::error_handler::RenderErrorPolicy {
    let mut note = format!("GPU error ({:?})\n{}", e.ty, e.description);
    if let Some(mut s) = main.get_resource_mut::<Settings>() {
        let off = Effects::of(Quality::Low);
        if s.fx != off {
            note += &format!("\n\nEffects that were on: {:?}\nAll effects were turned off. Start the game again, then turn them back on one by one in Settings > Effects.", s.fx);
            s.fx = off;
            if main.get_resource::<crate::demo::Still>().is_none() {
                main.resource::<Settings>().write();
            }
        }
    }
    crate::crash(&note);
    main.write_message(AppExit::error());
    bevy::render::error_handler::RenderErrorPolicy::StopRendering
}

/// Ilang shader pa ang kino-compile ng driver. Habang mayroon, itim o wala pa ang ibang bagay.
pub static LEFT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn compiling() -> usize {
    LEFT.load(std::sync::atomic::Ordering::Relaxed)
}
fn count(c: Res<bevy::render::render_resource::PipelineCache>) {
    LEFT.store(c.waiting_pipelines().count(), std::sync::atomic::Ordering::Relaxed);
}

pub struct GandaPlugin;
impl Plugin for GandaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(bevy::render::error_handler::RenderErrorHandler(refused));
        app.add_plugins((MaterialPlugin::<BalatMat>::default(), MaterialPlugin::<BuhokMat>::default(), MaterialPlugin::<ButilMat>::default(), FullscreenMaterialPlugin::<Kulay>::default(), FullscreenMaterialPlugin::<Linis>::default(), crate::shockwave::ShockwavePlugin))
            .add_systems(Startup, begin.after(crate::assets::load))
            .add_systems(Update, (apply, grade, dust))
            .add_systems(PostUpdate, alon.after(TransformSystems::Propagate))
            .add_systems(PostUpdate, mirror.after(crate::demo::photo).before(TransformSystems::Propagate));
        if let Some(r) = app.get_sub_app_mut(bevy::render::RenderApp) {
            r.add_systems(bevy::render::Render, count);
        }
    }
}

fn begin(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<ButilMat>>, lib: Res<crate::assets::Library>) {
    let mut r = rand::rngs::StdRng::seed_from_u64(41);
    let meshes: Vec<_> = [1usize, 12, 32, 80, 200, 520].into_iter().map(|n| {
        let (mut p, mut uv, mut ix) = (vec![], vec![], vec![]);
        for i in 0..n as u32 {
            let c = [r.random::<f32>(), r.random(), r.random()];
            for q in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0f32]] {
                p.push(c);
                uv.push(q);
            }
            let b = i * 4;
            ix.extend([b, b + 1, b + 2, b, b + 2, b + 3, b + 2, b + 1, b, b + 3, b + 2, b]);
        }
        let k = p.len();
        let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; k]).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix));
        (n, meshes.add(m))
    }).collect();
    let b = Butil { meshes };
    let motes = Buga { uri: Uri::Lutang, count: 520, at: Vec3::ZERO, dir: Vec3::Y, speed: 0.0, spread: 0.0, size: 0.0035, life: 1.0, gravity: 0.0, color: Vec4::new(2.2, 1.5, 0.8, 0.55), floor: 0.0, wide: 0.0 };
    commands.spawn((Lutang, b.make(&mut mats, &lib, motes, 0.0), Visibility::Hidden));
    commands.insert_resource(b);
    // numinipis papunta sa gilid, para walang nakikitang kanto ang kahon ng hamog sa langit
    let n = 24usize;
    let at = |i: usize| (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
    let soft: Vec<u8> = (0..n * n * n).map(|i| {
        let (x, y, z) = (at(i % n), at(i / n % n), at(i / n / n));
        let side = (1.0 - (x * x + z * z).sqrt()).clamp(0.0, 1.0);
        let up = (1.0 - (y.max(0.0))).clamp(0.0, 1.0);
        (side * side * (3.0 - 2.0 * side) * up * 255.0) as u8
    }).collect();
    let mut soft = Image::new(bevy::render::render_resource::Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: n as u32 }, bevy::render::render_resource::TextureDimension::D3, soft, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    soft.sampler = bevy::image::ImageSampler::linear();
    commands.spawn((Hamog, FogVolume { density_factor: 0.0, density_texture: Some(images.add(soft)), ..default() }, Transform::from_scale(Vec3::new(320.0, 60.0, 320.0)), Visibility::Hidden));
    let image = images.add(Image::new_target_texture(64, 64, TextureFormat::Rgba16Float, None));
    commands.insert_resource(Salamin { image: image.clone(), size: UVec2::splat(64), plane: 0.0 });
    commands.spawn((SalaminCam, bevy::render::view::NoIndirectDrawing, bevy::core_pipeline::prepass::DepthPrepass, bevy::core_pipeline::prepass::NormalPrepass, Camera3d::default(), Camera { order: -2, is_active: false, ..default() }, RenderTarget::Image(image.into()), Hdr, Msaa::Off, Tonemapping::None, Exposure { ev100: 9.7 }, Projection::from(PerspectiveProjection { near: 0.05, far: 2500.0, ..default() }), Transform::default()));
}

/// Ikabit o tanggalin ang bawat epekto ayon sa Settings.
#[allow(clippy::type_complexity)]
fn apply(mut commands: Commands, s: Res<Settings>, cams: Query<Entity, With<MainCam>>, added: Query<(), Added<Camera3d>>, mut sun: Query<(Entity, &mut DirectionalLight), With<Sun>>, mut skin: ResMut<Assets<BalatMat>>, mut hair: ResMut<Assets<BuhokMat>>, mut last: Local<Option<(Effects, Quality)>>) {
    if *last == Some((s.fx, s.quality)) && added.is_empty() {
        return;
    }
    *last = Some((s.fx, s.quality));
    let f = s.fx;
    for c in &cams {
        let mut c = commands.entity(c);
        c.insert(RenderLayers::from_layers(&[0, HAND_LAYER]));
        if f.ao {
            c.insert(ScreenSpaceAmbientOcclusion { quality_level: match s.quality { Quality::Ultra => ScreenSpaceAmbientOcclusionQualityLevel::Ultra, Quality::High => ScreenSpaceAmbientOcclusionQualityLevel::High, _ => ScreenSpaceAmbientOcclusionQualityLevel::Medium }, radius: 0.55, ..default() });
        } else {
            c.remove::<ScreenSpaceAmbientOcclusion>();
        }
        if f.soft {
            c.insert(ContactShadows { linear_steps: 12, thickness: 0.12, length: 0.35 });
        } else {
            c.remove::<ContactShadows>();
        }
        // Kasama dapat ang NormalPrepass: kung DepthPrepass lang, hindi isinasama ng Bevy ang unti-unting paglaho
        // (VisibilityRange) sa depth, at nagiging itim na butas ang damo at punong dapat ay naglaho na.
        use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass};
        if f.ao || f.soft { c.insert((DepthPrepass, NormalPrepass)); } else { c.remove::<NormalPrepass>(); }
        if !(f.ao || f.soft || f.blur) { c.remove::<DepthPrepass>(); }
        if !f.blur { c.remove::<MotionVectorPrepass>(); }
        if f.blur {
            c.insert(MotionBlur { shutter_angle: 0.32, samples: if s.quality >= Quality::High { 3 } else { 2 } });
        } else {
            c.remove::<MotionBlur>();
        }
        if f.volume {
            c.insert(VolumetricFog { ambient_intensity: 0.0, step_count: match s.quality { Quality::Ultra => 64, Quality::High => 40, _ => 24 }, jitter: 0.0, ..default() });
        } else {
            c.remove::<VolumetricFog>();
        }
        if f.bloom || f.blur {
            c.insert(Linis { k: Vec4::new(48.0, crate::knob("SIRA", 0.0), 0.0, 0.0) });
        } else {
            c.remove::<Linis>();
        }
        if !f.grade {
            c.remove::<Kulay>();
        }
    }
    for (e, mut d) in &mut sun {
        // laki ng araw sa langit: mas malayo ang pinagmulan ng anino, mas malambot ang gilid
        d.soft_shadow_size = f.soft.then_some(crate::knob("SOFT", 7.0));
        d.contact_shadows_enabled = f.soft;
        if f.volume { commands.entity(e).insert(VolumetricLight); } else { commands.entity(e).remove::<VolumetricLight>(); }
    }
    let ids: Vec<_> = skin.ids().collect();
    for i in ids {
        if let Some(mut m) = skin.get_mut(i) {
            m.extension.k.x = f.sss as i32 as f32;
        }
    }
    let ids: Vec<_> = hair.ids().collect();
    for i in ids {
        if let Some(mut m) = hair.get_mut(i) {
            m.extension.k.x = f.hair as i32 as f32;
        }
    }
}

fn grade(mut commands: Commands, s: Res<Settings>, p: Res<Panahon>, time: Res<Time>, cam: Query<Entity, With<MainCam>>, mut fog: Query<(&mut FogVolume, &mut Transform, &mut Visibility), With<Hamog>>, eye: Query<&GlobalTransform, With<MainCam>>) {
    if s.fx.grade {
        for c in &cam {
            commands.entity(c).insert(Kulay { t: Vec4::new(time.elapsed_secs_wrapped(), 0.0, 0.0, 0.0), ..kulay(p.now) });
        }
    }
    let Ok(e) = eye.single() else { return };
    let at = e.translation();
    for (mut f, mut t, mut v) in &mut fog {
        // sinag ng araw sa hangin: pinakamalinaw sa golden hour at sa hamog
        let (dense, tint) = match p.now {
            Sky::Araw => (0.008, Color::linear_rgb(1.0, 0.72, 0.42)),
            Sky::Hamog => (0.006, Color::linear_rgb(1.0, 0.86, 0.66)),
            _ => (0.0, Color::WHITE),
        };
        // unti-unting nawawala paakyat, para walang biglang lipat habang bumabagsak
        let dense = dense * (1.0 - ((at.y - 34.0) / 50.0).clamp(0.0, 1.0));
        let on = s.fx.volume && dense > 0.0;
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        if !on {
            // binabasa pa rin ng Bevy ang nakatagong FogVolume, kaya gawin itong halos wala
            (f.density_factor, *t) = (0.0, Transform::from_xyz(0.0, -900.0, 0.0).with_scale(Vec3::splat(0.01)));
            continue;
        }
        (f.density_factor, f.light_tint) = (crate::knob("VOL", dense), tint);
        (f.absorption, f.scattering, f.scattering_asymmetry, f.light_intensity) = (0.0, 0.42, 0.72, crate::knob("VOLI", if p.now == Sky::Araw { 2.0 } else { 3.0 }));
        t.scale = Vec3::new(320.0, 60.0, 320.0);
        t.translation = Vec3::new(at.x, 24.0 + (at.y - 10.0).max(0.0) * 0.5, at.z);
    }
}

fn dust(s: Res<Settings>, p: Res<Panahon>, sun: Query<&Transform, With<Sun>>, mut mats: ResMut<Assets<ButilMat>>, mut q: Query<(&mut Visibility, &MeshMaterial3d<ButilMat>), With<Lutang>>) {
    for (mut v, m) in &mut q {
        if p.is_changed() && let (Some(mut m), Ok(t)) = (mats.get_mut(&m.0), sun.single()) {
            m.dir = t.back().as_vec3().extend(0.0);
        }
        v.set_if_neq(if s.fx.gpu && p.now == Sky::Araw { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Pangalawang camera na nasa ilalim ng tubig: baligtad na larawan ng mundo para sa mga sanaw at dagat.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn mirror(
    s: Res<Settings>, isla: Res<Isla>, mut m: ResMut<Salamin>, mut images: ResMut<Assets<Image>>, main: Query<(&Transform, &Projection, &Camera, Option<&Skybox>, Option<&DistanceFog>, Option<&EnvironmentMapLight>), (With<MainCam>, Without<SalaminCam>)>,
    mut cam: Query<(Entity, &mut Transform, &mut Projection, &mut Camera), With<SalaminCam>>, mut lupa: ResMut<Assets<LupaMat>>, mut dagat: ResMut<Assets<DagatMat>>, mut commands: Commands, p: Res<Panahon>, mut was: Local<bool>, mut sent: Local<Option<(Vec4, UVec2)>>,
) {
    let (Ok((t, pr, c, sky, fog, env)), Ok((e, mut rt, mut rp, mut rc))) = (main.single(), cam.single_mut()) else { return };
    let on = s.fx.reflect && c.is_active && t.translation.y < 60.0;
    if rc.is_active != on {
        rc.is_active = on;
    }
    let set = |lupa: &mut Assets<LupaMat>, dagat: &mut Assets<DagatMat>, vp: Mat4, k: Vec4, im: &Handle<Image>| {
        let ids: Vec<_> = lupa.ids().collect();
        for i in ids {
            if let Some(mut x) = lupa.get_mut(i) { (x.extension.mirror, x.extension.glass, x.extension.image) = (vp, k, im.clone()); }
        }
        let ids: Vec<_> = dagat.ids().collect();
        for i in ids {
            if let Some(mut x) = dagat.get_mut(i) { (x.extension.mirror, x.extension.glass, x.extension.image) = (vp, k, im.clone()); }
        }
    };
    if !on {
        if *was {
            set(&mut lupa, &mut dagat, Mat4::IDENTITY, Vec4::ZERO, &m.image);
        }
        *was = false;
        *sent = None;
        return;
    }
    *was = true;
    // kalahati ng laki ng larawan
    let size = (c.physical_viewport_size().unwrap_or(UVec2::new(1280, 720)) / 2).max(UVec2::splat(64));
    if size != m.size {
        m.size = size;
        m.image = images.add(Image::new_target_texture(size.x, size.y, TextureFormat::Rgba16Float, None));
        commands.entity(e).insert(RenderTarget::Image(m.image.clone().into()));
    }
    // aling tubig ang nasa harap: dagat, o sanaw sa daan
    let f = t.forward().as_vec3().with_y(0.0).normalize_or(Vec3::NEG_Z);
    let w = &isla.0;
    let h = |d: f32| { let q = t.translation + f * d; w.height(q.x, q.z) };
    let sea = [6.0, 14.0, 26.0, 45.0].into_iter().any(|d| h(d) < -0.15);
    // hakbang-hakbang ang taas: ang pagbabago ng materyales sa bawat frame ay puwedeng magpakurap sa ibang GPU
    let want = if sea { 0.0 } else { h(7.0).min(t.translation.y - 0.4) };
    if (want - m.plane).abs() > 0.07 || sea {
        m.plane = if sea { 0.0 } else { (want * 12.0).round() / 12.0 };
    }
    let y = m.plane;
    if t.translation.y < y + 0.15 {
        return;
    }
    // baligtad na posisyon at tingin; kaliwa-kanan ay binabaligtad sa shader sa pamamagitan ng `vp`
    let flip = |v: Vec3| Vec3::new(v.x, -v.y, v.z);
    let pos = Vec3::new(t.translation.x, 2.0 * y - t.translation.y, t.translation.z);
    *rt = Transform::from_translation(pos).looking_to(flip(t.forward().as_vec3()), flip(t.up().as_vec3()));
    if let (Projection::Perspective(a), Projection::Perspective(b)) = (pr, rp.as_mut()) {
        // sa sanaw, malalapit lang ang nakikita: mas magaan
        (b.fov, b.aspect_ratio, b.far) = (a.fov, a.aspect_ratio, if sea { 2500.0 } else { 320.0 });
    }
    let k = Vec4::new(1.0, y, if p.now == Sky::Ulan { 1.0 } else { 0.0 }, 0.0);
    if *sent != Some((k, size)) {
        *sent = Some((k, size));
        set(&mut lupa, &mut dagat, Mat4::IDENTITY, k, &m.image);
    }
    let mut ec = commands.entity(e);
    if let Some(x) = sky { ec.insert(x.clone()); }
    if let Some(x) = fog { ec.insert(x.clone()); }
    if let Some(x) = env { ec.insert(x.clone()); }
}
