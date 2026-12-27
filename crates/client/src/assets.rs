//! Materials, textures at mapa.
use crate::settings::{Quality, Settings};
use crate::bc::Kind;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::GltfMaterialName;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::pbr::Lightmap;
use bevy::prelude::*;
use bevy::render::render_resource::WgpuFeatures;
use bevy::render::renderer::RenderDevice;
use shared::WeaponId;
use std::collections::HashMap;

/// Papunta sa araw. Kapareho dapat ng SUN sa tools/blender/map.py.
pub const SUN_DIR: Vec3 = Vec3::new(-0.62, 0.47, 0.55);

struct Pending {
    file: String,
    srgb: bool,
    kind: Kind,
    target: Handle<Image>,
    raw: Option<Handle<Image>>,
}

#[derive(Resource)]
pub struct Library {
    pub materials: HashMap<String, Handle<StandardMaterial>>,
    pub guns: HashMap<WeaponId, Handle<WorldAsset>>,
    pub soldiers: [Handle<WorldAsset>; 2],
    pub hands: Handle<WorldAsset>,
    pub display: Handle<Font>,
    pub body: Handle<Font>,
    pub flash: Handle<StandardMaterial>,
    pub smoke: Handle<Image>,
    pub hole: Handle<StandardMaterial>,
    pub blob: Handle<StandardMaterial>,
    pub minimap: Handle<Image>,
    pub vignette: Handle<Image>,
    raw_light: [Handle<Image>; 2],
    pub light: Option<[Handle<Image>; 2]>,
    need_mips: Vec<Pending>,
    total: usize,
}
impl Library {
    pub fn text(&self, size: f32) -> TextFont {
        TextFont { font: self.body.clone().into(), font_size: FontSize::Px(size), ..default() }
    }
    pub fn title(&self, size: f32) -> TextFont {
        TextFont { font: self.display.clone().into(), font_size: FontSize::Px(size), ..default() }
    }
    pub fn progress(&self) -> (usize, usize) {
        (self.total - self.need_mips.len(), self.total)
    }
    pub fn loading(&self) -> bool {
        self.light.is_none() || !self.need_mips.is_empty()
    }
}

pub fn gun_file(w: WeaponId) -> &'static str {
    match w {
        WeaponId::Ar4 => "ar4",
        WeaponId::Rk7 => "rk7",
        WeaponId::Sm9 => "sm9",
        WeaponId::Lr7 => "lr7",
        WeaponId::P12 => "p12",
        WeaponId::Bolo => "bolo",
        WeaponId::Frag => "frag",
    }
}

pub fn load(mut commands: Commands, server: Res<AssetServer>, mut mats: ResMut<Assets<StandardMaterial>>, images: Res<Assets<Image>>) {
    let mut need_mips = vec![];
    // reserved muna ang handle; ilan-ilan lang ang aktwal na nilo-load para hindi lumobo ang memory
    let mut img = |file: String, srgb: bool| -> Handle<Image> {
        let h = images.reserve_handle();
        let kind = if file.ends_with("_n.jpg") { Kind::Normal } else if srgb { Kind::Color } else { Kind::Data };
        need_mips.push(Pending { file, srgb, kind, target: h.clone(), raw: None });
        h
    };
    let mut materials = HashMap::new();
    let names = [
        "asphalt", "floor", "concrete", "brick", "plaster", "container0", "container1", "container2", "container3", "barrel", "metal", "steel", "sheet", "bark", "rail", "dirt", "wood", "gunwood",
        "camo_alpha", "camo_bravo", "nylon", "nylon_dark", "burlap", "gunmetal", "polymer", "leather",
    ];
    let mut maps: HashMap<&str, (Handle<Image>, Handle<Image>)> = HashMap::new();
    for n in names {
        let shared = n.trim_end_matches(char::is_numeric);
        let (orm, normal) = maps.entry(shared).or_insert_with(|| (img(format!("{shared}_orm.jpg"), false), img(format!("{shared}_n.jpg"), false))).clone();
        let m = StandardMaterial {
            base_color_texture: Some(img(format!("{n}_c.jpg"), true)),
            normal_map_texture: Some(normal),
            metallic_roughness_texture: Some(orm.clone()),
            occlusion_texture: Some(orm),
            perceptual_roughness: 1.0,
            metallic: 1.0,
            reflectance: 0.4,
            lightmap_exposure: crate::knob("LM", 1300.0),
            ..default()
        };
        materials.insert(n.to_string(), mats.add(m));
    }
    let plain = |r: f32, g: f32, b: f32, rough: f32, metallic: f32| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        perceptual_roughness: rough,
        metallic,
        lightmap_exposure: crate::knob("LM", 1300.0),
        ..default()
    };
    materials.insert("dark".into(), mats.add(plain(0.1, 0.1, 0.11, 0.6, 0.2)));
    materials.insert("mountain".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(0.05, 0.09, 0.05), perceptual_roughness: 1.0, reflectance: 0.0, ..default() }));
    materials.insert("coconut".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(0.16, 0.15, 0.04), perceptual_roughness: 0.6, ..default() }));
    materials.insert("foliage_stem".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(0.12, 0.17, 0.05), perceptual_roughness: 0.7, ..default() }));
    let overlay = |tex: Handle<Image>, rough: f32, bias: f32| StandardMaterial {
        base_color_texture: Some(tex),
        perceptual_roughness: rough,
        reflectance: 0.45,
        alpha_mode: AlphaMode::Blend,
        depth_bias: bias,
        lightmap_exposure: crate::knob("LM", 1300.0),
        ..default()
    };
    materials.insert("decals".into(), mats.add(overlay(img("decals.png".into(), true), 0.78, 12.0)));
    materials.insert("puddle".into(), mats.add(overlay(img("puddle.png".into(), true), 0.05, 24.0)));
    materials.insert(
        "foliage".into(),
        mats.add(StandardMaterial {
            base_color: Color::linear_rgb(0.72, 0.72, 0.66),
            base_color_texture: Some(img("foliage.png".into(), true)),
            perceptual_roughness: 0.62,
            reflectance: 0.3,
            alpha_mode: AlphaMode::Mask(0.42),
            double_sided: true,
            cull_mode: None,
            diffuse_transmission: 0.35,
            ..default()
        }),
    );
    materials.insert("patch".into(), mats.add(plain(0.55, 0.12, 0.1, 0.8, 0.0)));
    materials.insert("brass".into(), mats.add(plain(0.8, 0.62, 0.3, 0.35, 1.0)));
    materials.insert("blade".into(), mats.add(plain(0.7, 0.71, 0.73, 0.32, 0.9)));
    materials.insert("lens".into(), mats.add(plain(0.05, 0.1, 0.2, 0.08, 0.3)));
    materials.insert(
        "glass".into(),
        mats.add(StandardMaterial { base_color: Color::srgba(0.6, 0.75, 0.9, 0.06), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.1, ..default() }),
    );
    materials.insert(
        "lampglow".into(),
        mats.add(StandardMaterial { base_color: Color::WHITE, emissive: LinearRgba::rgb(9000.0, 7000.0, 4600.0), ..default() }),
    );
    let sprite = |tex: Handle<Image>, mode, color: Color| StandardMaterial {
        base_color: color,
        base_color_texture: Some(tex),
        unlit: true,
        alpha_mode: mode,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    };
    let flash = mats.add(sprite(server.load("textures/flash.png"), AlphaMode::Add, Color::LinearRgba(LinearRgba::rgb(7.0, 6.2, 5.0))));
    let hole = mats.add(StandardMaterial { depth_bias: 50.0, ..sprite(server.load("textures/hole.png"), AlphaMode::Blend, Color::WHITE) });
    let blob = mats.add(StandardMaterial { depth_bias: 40.0, ..sprite(server.load("textures/blob.png"), AlphaMode::Blend, Color::WHITE) });
    let scene = |f: &str| server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{f}.glb")));
    let linear = |f: &'static str| server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false).load(f);

    commands.spawn((MapRoot, WorldAssetRoot(scene("map")), Transform::default(), Visibility::Hidden));
    commands.insert_resource(Library {
        materials,
        guns: WeaponId::ALL.into_iter().map(|w| (w, scene(gun_file(w)))).collect(),
        soldiers: [scene("soldier_alpha"), scene("soldier_bravo")],
        hands: scene("hands"),
        display: server.load("fonts/display.ttf"),
        body: server.load("fonts/body.ttf"),
        flash,
        smoke: server.load("textures/smoke.png"),
        hole,
        blob,
        minimap: server.load("textures/minimap.png"),
        vignette: server.load("textures/vignette.png"),
        raw_light: [linear("maps/bodega_full.jpg"), linear("maps/bodega_indirect.jpg")],
        light: None,
        total: need_mips.len(),
        need_mips,
    });
}

/// Gumawa ng mipmaps at i-compress sa BC7/BC5. Sabay-sabay sa lahat ng CPU core.
/// Kapag mas mababa sa High, tinatapon ang pinakamalaking mip kaya 1/4 na lang ang VRAM.
pub fn mipmaps(mut lib: ResMut<Library>, mut images: ResMut<Assets<Image>>, server: Res<AssetServer>, s: Res<Settings>, dev: Option<Res<RenderDevice>>) {
    if lib.need_mips.is_empty() {
        return;
    }
    let bc = dev.is_some_and(|d| d.features().contains(WgpuFeatures::TEXTURE_COMPRESSION_BC));
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let half = s.quality < Quality::High;
    let mut work = vec![];
    for p in lib.need_mips.iter_mut().take(cores + 2) {
        match &p.raw {
            None => {
                let srgb = p.srgb;
                let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::Repeat,
                    address_mode_v: ImageAddressMode::Repeat,
                    mag_filter: ImageFilterMode::Linear,
                    min_filter: ImageFilterMode::Linear,
                    mipmap_filter: ImageFilterMode::Linear,
                    anisotropy_clamp: crate::knob("ANISO", 16.0) as u16,
                    ..default()
                });
                p.raw = Some(
                    server
                        .load_builder()
                        .with_settings(move |s: &mut ImageLoaderSettings| {
                            s.is_srgb = srgb;
                            s.sampler = sampler.clone();
                            // hindi ito iginuguhit; ang naprosesong kopya ang papunta sa GPU
                            s.asset_usage = RenderAssetUsages::MAIN_WORLD;
                        })
                        .load(format!("textures/{}", p.file)),
                );
            }
            Some(h) => {
                if work.len() < cores
                    && let Some(im) = images.remove(h)
                {
                    work.push((p.target.clone(), p.kind, im));
                }
            }
        }
    }
    std::thread::scope(|sc| {
        for (_, kind, im) in &mut work {
            sc.spawn(move || crate::bc::process(im, *kind, bc, half));
        }
    });
    for (h, _, im) in work {
        images.insert(&h, im).ok();
        lib.need_mips.retain(|x| x.target != h);
    }
}

/// 8-bit sqrt JPG -> shared-exponent HDR.
pub fn lightmaps(mut lib: ResMut<Library>, mut images: ResMut<Assets<Image>>, s: Res<Settings>) {
    if lib.light.is_some() {
        return;
    }
    let half = s.quality == Quality::Low;
    let (Some(a), Some(b)) = (images.get(&lib.raw_light[0]), images.get(&lib.raw_light[1])) else { return };
    let (a, b) = (crate::bc::hdr(a, half), crate::bc::hdr(b, half));
    lib.light = Some([images.add(a), images.add(b)]);
    for h in std::mem::take(&mut lib.raw_light) {
        images.remove(&h);
    }
}

/// Nasa unang-tao na layer ang lahat ng nasa ilalim nito.
#[derive(Component)]
pub struct ViewModelRoot;
/// Kung anong camo ang papalit sa generic na "camo".
#[derive(Component)]
pub struct Camo(pub &'static str);

/// Ipalit ang tunay na materials ayon sa pangalan na galing sa Blender.
pub fn dress(
    mut commands: Commands, q: Query<(Entity, &GltfMaterialName, &Mesh3d), Added<GltfMaterialName>>, parents: Query<&ChildOf>, vm: Query<(), With<ViewModelRoot>>,
    camo: Query<&Camo>, lib: Res<Library>, meshes: Res<Assets<Mesh>>,
) {
    for (e, name, mesh) in &q {
        let mut key = name.0.as_str();
        let mut view = false;
        for a in parents.iter_ancestors(e) {
            view |= vm.contains(a);
            if key == "camo"
                && let Ok(c) = camo.get(a)
            {
                key = c.0;
            }
        }
        let mut ec = commands.entity(e);
        if let Some(m) = lib.materials.get(key) {
            ec.insert(MeshMaterial3d(m.clone()));
        } else {
            warn!("walang material na {key}");
        }
        if view {
            ec.insert((InHand, NotShadowCaster, NoFrustumCulling));
        } else if meshes.get(mesh).is_some_and(|m| m.contains_attribute(Mesh::ATTRIBUTE_UV_1)) {
            ec.insert(Baked);
        }
        if matches!(key, "glass" | "lampglow" | "decals" | "puddle" | "mountain") {
            ec.insert(NotShadowCaster);
        }
    }
}

#[derive(Component)]
pub struct Baked;
#[derive(Component)]
pub struct MapRoot;

/// Ipakita lang ang mapa kapag nakakabit na ang materials at lightmap ng lahat ng bahagi.
/// Kapag naiguhit ito nang mas maaga, hindi tugma ang pipeline at nagka-crash ang renderer.
pub fn reveal(lib: Res<Library>, waiting: Query<(), (With<Baked>, Without<Lightmap>)>, ready: Query<(), (With<Baked>, With<Lightmap>)>, mut root: Query<&mut Visibility, With<MapRoot>>, mut calm: Local<u8>) {
    let ok = !lib.loading() && waiting.is_empty() && !ready.is_empty();
    *calm = if ok { calm.saturating_add(1) } else { 0 };
    if *calm > 3 {
        for mut v in &mut root {
            v.set_if_neq(Visibility::Inherited);
        }
    }
}
/// Bahagi ng baril o kamay sa unang-taong view.
#[derive(Component)]
pub struct InHand;
#[derive(Component)]
pub struct Sun;

pub fn apply_quality(
    mut commands: Commands, s: Res<Settings>, lib: Res<Library>, q: Query<(Entity, Option<&Lightmap>), With<Baked>>, mut sun: Query<&mut DirectionalLight, With<Sun>>,
) {
    let Some(l) = &lib.light else { return };
    let low = s.quality == Quality::Low;
    let want = &l[if low { 0 } else { 1 }];
    for (e, have) in &q {
        if have.is_none_or(|h| h.image != *want) {
            commands.entity(e).insert(Lightmap { image: want.clone(), uv_rect: Rect::new(0.0, 0.0, 1.0, 1.0), bicubic_sampling: s.quality == Quality::Ultra });
        }
    }
    for mut d in &mut sun {
        if d.shadow_maps_enabled == low || d.affects_lightmapped_mesh_diffuse == low {
            d.shadow_maps_enabled = !low;
            d.affects_lightmapped_mesh_diffuse = !low;
        }
    }
}
