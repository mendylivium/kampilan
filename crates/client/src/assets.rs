//! Materials at textures.
use crate::bc::Kind;
use crate::isla::{HanginExt, HanginMat};
use crate::settings::{Quality, Settings};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::GltfMaterialName;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, NotShadowCaster};
use crate::ganda::{BalatExt, BalatMat, BuhokExt, BuhokMat};
use bevy::prelude::*;
use bevy::render::render_resource::WgpuFeatures;
use bevy::render::renderer::RenderDevice;
use shared::{LOOKS, WeaponId};
use std::collections::HashMap;

/// Papunta sa araw.
pub const SUN_DIR: Vec3 = Vec3::new(-0.590, 0.614, 0.524);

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
    pub people: Vec<Handle<WorldAsset>>,
    pub arms: Vec<Handle<WorldAsset>>,
    pub leaves: Handle<HanginMat>,
    /// Balat at damit ng mga tauhan, may subsurface scattering.
    pub skins: HashMap<String, Handle<BalatMat>>,
    pub hairs: HashMap<String, Handle<BuhokMat>>,
    pub display: Handle<Font>,
    pub body: Handle<Font>,
    pub flash: Handle<StandardMaterial>,
    pub smoke: Handle<Image>,
    /// Makapal at maitim: tambutso at sunog.
    pub usok: Handle<Image>,
    /// Apoy at usok ng pagsabog, 8x8 na larawan (tools/fx/sabog.rs); ang huli ay may kulay na, para sa Low.
    pub sabog: [Handle<Image>; 2],
    pub sabog_low: Handle<Image>,
    /// Sunog na lupa.
    pub scorch: Handle<StandardMaterial>,
    pub flame: Handle<Image>,
    /// Apoy sa basahan ng molotov.
    pub wick: Handle<StandardMaterial>,
    pub hole: Handle<StandardMaterial>,
    pub blob: Handle<StandardMaterial>,
    pub map: Handle<Image>,
    pub vignette: Handle<Image>,
    pub grass: Handle<Image>,
    pub zone: Handle<Image>,
    pub wave: Handle<Image>,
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
        !self.need_mips.is_empty()
    }
    /// Material ayon sa pangalan galing sa Blender; may ibang kulay ang pintura, bubong at container bawat gusali.
    pub fn tinted(&self, name: &str, tint: u8) -> Handle<StandardMaterial> {
        let k = match name {
            "paint" => format!("paint{}", tint % 6),
            "roof" => format!("roof{}", tint % 4),
            "container" => format!("container{}", tint % 4),
            _ => name.to_string(),
        };
        self.materials.get(&k).or_else(|| self.materials.get(name)).cloned().unwrap_or_else(|| {
            warn!("walang material na {name}");
            self.materials["dark"].clone()
        })
    }
}

/// Modelo at pintura ng sasakyan. May dalawang disenyo ang jeep: ang una (0-3) at ang may bilog na likod (4 pataas).
/// Mga modelo ng sasakyan; sa cars.rs pinipinturahan.
const KOTSE: [&str; 11] = ["jeep", "jeepb", "trike", "motor", "scoot", "ebike", "tank", "hukay", "dozer", "pickup", "trak"];
pub fn body(k: shared::Ride, paint: u8) -> (&'static str, u8) {
    let p = paint % k.stats().paints;
    if k == shared::Ride::Jeep && p >= 4 { ("jeepb", p - 4) } else { (k.stats().file, p) }
}
impl Library {
    pub fn car(&self, k: shared::Ride, paint: u8, burnt: bool, lit: bool) -> Handle<StandardMaterial> {
        let (f, i) = body(k, paint);
        let n = if i == 0 { f.to_string() } else { format!("{f}{i}") };
        if burnt {
            return self.materials["sunog"].clone();
        }
        self.materials.get(&format!("{n}_ilaw")).filter(|_| lit).unwrap_or_else(|| &self.materials[&n]).clone()
    }
}

/// Larawan na datos (hindi kulay): walang sRGB.
pub fn linear_image(server: &AssetServer, f: &str) -> Handle<Image> {
    server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false).load(f.to_string())
}

pub fn load(mut commands: Commands, server: Res<AssetServer>, mut mats: ResMut<Assets<StandardMaterial>>, mut windy: ResMut<Assets<HanginMat>>, mut balat: ResMut<Assets<BalatMat>>, mut buhok: ResMut<Assets<BuhokMat>>, images: Res<Assets<Image>>) {
    let mut need_mips = vec![];
    // reserved muna ang handle; ilan-ilan lang ang aktwal na nilo-load para hindi lumobo ang memory
    let mut img = |file: String, srgb: bool| -> Handle<Image> {
        let h = images.reserve_handle();
        let kind = if file.ends_with("_n.jpg") { Kind::Normal } else if file.ends_with("_hair.webp") { Kind::Hibla } else if srgb { Kind::Color } else { Kind::Data };
        need_mips.push(Pending { file, srgb, kind, target: h.clone(), raw: None });
        h
    };
    let mut materials = HashMap::new();
    let (mut skins, mut hairs) = (HashMap::new(), HashMap::new());
    let names: Vec<String> = [
        "asphalt", "floor", "concrete", "container0", "container1", "container2", "container3", "metal", "steel", "bark", "rail", "wood", "burlap", "paint", "wallin", "hollow", "bamboo", "roof", "yero", "tiles", "planks", "pawid", "bato1", "bato2",
        "k30_acc", "trapal", "graba", "tinda", "korte", "rocket", "bala81", "mortar_t", "sunog", "tatak", "paninda", "c130", "parasyut",
    ]
    .into_iter()
    .map(String::from)
    .chain([("jeep", 4), ("jeepb", 6), ("trike", 6), ("motor", 8), ("scoot", 5), ("ebike", 5), ("tank", 2), ("hukay", 2), ("dozer", 2), ("pickup", 3), ("trak", 3)].into_iter().flat_map(|(k, n)| (0..n).map(move |i| if i == 0 { k.to_string() } else { format!("{k}{i}") })))
    .chain(crate::rig::armas().map(|w| w.stats().file.to_string()))
    .chain(["salamin".to_string(), "kontrol".to_string()])
    .chain(LOOKS.iter().map(|l| l.0.to_string()))
    // mga props na na-scan; galing sa mga modelo ng gusali
    .chain(include_str!("../../../assets/textures/props.txt").lines().filter(|l| !l.is_empty()).map(String::from))
    .collect();
    let mut maps: HashMap<&str, (Handle<Image>, Handle<Image>)> = HashMap::new();
    let mut lamps: HashMap<&str, Handle<Image>> = HashMap::new();
    let lm = crate::knob("LM", 330.0);
    for n in &names {
        let shared = ["container", "jeepb", "jeep", "trike", "motor", "scoot", "ebike", "tank", "hukay", "dozer", "pickup", "trak"].into_iter().find(|k| n.starts_with(k)).unwrap_or(n);
        let (orm, normal) = maps.entry(shared).or_insert_with(|| (img(format!("{shared}_orm.jpg"), false), img(format!("{shared}_n.jpg"), false))).clone();
        let m = StandardMaterial {
            base_color_texture: Some(img(format!("{n}_c.jpg"), true)),
            normal_map_texture: Some(normal),
            metallic_roughness_texture: Some(orm.clone()),
            occlusion_texture: Some(orm),
            perceptual_roughness: 1.0,
            metallic: 1.0,
            reflectance: 0.4,
            lightmap_exposure: lm,
            ..default()
        };
        // balat na kayumanggi: mas malalim kaysa sa orihinal na litrato
        let m = if LOOKS.iter().any(|l| l.0 == n.as_str()) { StandardMaterial { base_color: Color::linear_rgb(0.80, 0.735, 0.70), reflectance: 0.32, ..m } } else { m };
        if LOOKS.iter().any(|l| l.0 == n.as_str()) {
            skins.insert(n.to_string(), balat.add(BalatMat { base: m.clone(), extension: BalatExt { k: Vec4::new(1.0, 0.0, 0.0, 0.0) } }));
        }
        if n == "sunog" {
            // bagong sabog: may baga pa sa mga siwang
            let e = img("sunog_e.jpg".into(), true);
            materials.insert("sunog_baga".into(), mats.add(StandardMaterial { emissive: LinearRgba::rgb(2.2, 2.2, 2.2), emissive_texture: Some(e), ..m.clone() }));
        }
        if let Some(k) = ["motor", "scoot", "ebike", "tank", "hukay", "dozer", "pickup", "trak"].into_iter().find(|k| n.starts_with(k)) {
            // may nagmamaneho: bukas ang mga ilaw
            let e = lamps.entry(k).or_insert_with(|| img(format!("{k}_e.jpg"), true)).clone();
            materials.insert(format!("{n}_ilaw"), mats.add(StandardMaterial { emissive: LinearRgba::rgb(3.2, 3.2, 3.2), emissive_texture: Some(e), ..m.clone() }));
        }
        let mut tint = |i: usize, c: [f32; 3]| {
            let t = StandardMaterial { base_color: Color::linear_rgb(c[0], c[1], c[2]), ..m.clone() };
            materials.insert(format!("{n}{i}"), mats.add(t));
        };
        if n == "wallin" {
            // mas maaliwalas na loob ng bahay
            let t = StandardMaterial { base_color: Color::linear_rgb(1.45, 1.42, 1.34), ..m.clone() };
            materials.insert(n.to_string(), mats.add(t));
            continue;
        }
        if n == "paint" {
            // kupas na kulay ng mga bahay sa probinsya
            for (i, c) in [[0.80, 0.78, 0.70], [0.42, 0.66, 0.60], [0.82, 0.62, 0.36], [0.46, 0.60, 0.76], [0.80, 0.50, 0.42], [0.62, 0.72, 0.44]].into_iter().enumerate() {
                tint(i, c);
            }
        } else if n == "roof" {
            for (i, c) in [[0.62, 0.62, 0.62], [0.50, 0.16, 0.11], [0.18, 0.34, 0.24], [0.62, 0.40, 0.28]].into_iter().enumerate() {
                tint(i, c);
            }
        }
        if n == "paint" {
            // pintura ng mga tindahan: ang kulay ay nasa mismong modelo, hindi nag-iiba bawat gusali
            materials.insert("pinta".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(1.75, 1.75, 1.72), ..m.clone() }));
        }
        if n == "tiles" {
            // malinis at maputing sahig ng tindahan
            materials.insert("baldosa".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(2.5, 2.5, 2.45), ..m.clone() }));
        }
        if n == "parasyut" {
            // manipis na tela: kita sa magkabilang panig at tinatagusan ng araw
            materials.insert(n.to_string(), mats.add(StandardMaterial { metallic: 0.0, double_sided: true, cull_mode: None, diffuse_transmission: 0.30, ..m }));
            continue;
        }
        materials.insert(n.to_string(), mats.add(m));
    }
    materials.insert("elisi_d".into(), mats.add(StandardMaterial { base_color_texture: Some(server.load("textures/elisi_d.png")), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.6, cull_mode: None, double_sided: true, ..default() }));
    let plain = |r: f32, g: f32, b: f32, rough: f32, metallic: f32| StandardMaterial { base_color: Color::srgb(r, g, b), perceptual_roughness: rough, metallic, lightmap_exposure: lm, ..default() };
    materials.insert("dark".into(), mats.add(plain(0.1, 0.1, 0.11, 0.6, 0.2)));
    materials.insert("coconut".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(0.16, 0.15, 0.04), perceptual_roughness: 0.6, ..default() }));
    materials.insert("foliage_stem".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(0.12, 0.17, 0.05), perceptual_roughness: 0.7, ..default() }));
    let leaf = |tex: Handle<Image>, cut: f32| StandardMaterial {
        base_color: Color::linear_rgb(0.74, 0.74, 0.68),
        base_color_texture: Some(tex),
        perceptual_roughness: 0.85,
        reflectance: 0.14,
        alpha_mode: AlphaMode::Mask(cut),
        double_sided: true,
        cull_mode: None,
        diffuse_transmission: 0.35,
        ..default()
    };
    let leaves = windy.add(HanginMat { base: leaf(img("foliage.webp".into(), true), 0.42), extension: HanginExt { wind: Vec4::new(0.045, 0.0, 1.0, 0.0), blast: Vec4::ZERO, push: Vec4::ZERO } });
    materials.insert("billboard".into(), mats.add(StandardMaterial { base_color: Color::linear_rgb(0.50, 0.52, 0.44), reflectance: 0.03, perceptual_roughness: 1.0, diffuse_transmission: 0.1, ..leaf(img("billboard.webp".into(), true), 0.45) }));
    let foliage = windy.get(&leaves).unwrap().base.clone();
    materials.insert("foliage".into(), mats.add(foliage));
    materials.insert("signs".into(), mats.add(StandardMaterial { base_color_texture: Some(img("signs.webp".into(), true)), perceptual_roughness: 0.6, lightmap_exposure: lm, ..default() }));
    materials.insert("chute".into(), mats.add(StandardMaterial { perceptual_roughness: 0.8, reflectance: 0.2, double_sided: true, cull_mode: None, diffuse_transmission: 0.45, ..default() }));
    for (n, _) in LOOKS {
        let m = StandardMaterial { base_color_texture: Some(img(format!("{n}_hair.webp"), true)), perceptual_roughness: 0.78, reflectance: 0.16, alpha_mode: AlphaMode::Mask(0.38), double_sided: true, cull_mode: None, ..default() };
        hairs.insert(format!("{n}_hair"), buhok.add(BuhokMat { base: m.clone(), extension: BuhokExt { k: Vec4::X } }));
        materials.insert(format!("{n}_hair"), mats.add(m));
    }
    materials.insert("brass".into(), mats.add(plain(0.8, 0.62, 0.3, 0.35, 1.0)));
    materials.insert("pane".into(), mats.add(plain(0.10, 0.115, 0.125, 0.09, 0.0)));
    materials.insert("panel".into(), mats.add(plain(1.0, 1.0, 1.0, 0.42, 0.0)));
    materials.insert("lens".into(), mats.add(plain(0.05, 0.1, 0.2, 0.08, 0.3)));
    materials.insert("glass".into(), mats.add(StandardMaterial { base_color: Color::srgba(0.6, 0.75, 0.9, 0.06), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.1, ..default() }));
    materials.insert("lampglow".into(), mats.add(StandardMaterial { base_color: Color::WHITE, emissive: LinearRgba::rgb(5000.0, 4300.0, 3300.0), ..default() }));
    let sprite = |tex: Handle<Image>, mode, color: Color| StandardMaterial { base_color: color, base_color_texture: Some(tex), unlit: true, alpha_mode: mode, cull_mode: None, fog_enabled: false, ..default() };
    let flash = mats.add(sprite(server.load("textures/flash.png"), AlphaMode::Add, Color::LinearRgba(LinearRgba::rgb(7.0, 6.2, 5.0))));
    let hole = mats.add(StandardMaterial { depth_bias: 50.0, ..sprite(server.load("textures/hole.png"), AlphaMode::Blend, Color::WHITE) });
    let blob = mats.add(StandardMaterial { depth_bias: 40.0, ..sprite(server.load("textures/blob.png"), AlphaMode::Blend, Color::WHITE) });
    let flame = server.load("textures/apoy.png");
    let scorch = mats.add(StandardMaterial { depth_bias: 45.0, ..sprite(server.load("textures/sunog_lupa.png"), AlphaMode::Blend, Color::linear_rgb(1.5, 1.4, 1.25)) });
    let sabog = [img("sabog_a.png".into(), false), img("sabog_b.png".into(), false)];
    let sabog_low = img("sabog_l.png".into(), true);
    let wick = mats.add(sprite(flame.clone(), AlphaMode::Add, Color::LinearRgba(LinearRgba::rgb(2.6, 1.7, 0.9))));
    let scene = |f: String| server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{f}.glb")));
    let (grass, wave, zone) = (img("damo.webp".into(), true), img("alon.png".into(), false), img("zone.png".into(), true));

    commands.insert_resource(Library {
        materials,
        guns: WeaponId::ALL.into_iter().chain([WeaponId::Kal50, WeaponId::Remote]).map(|w| (w, scene(w.stats().file.into()))).collect(),
        people: LOOKS.iter().map(|l| scene(l.0.into())).collect(),
        arms: LOOKS.iter().map(|l| scene(format!("{}_fp", l.0))).collect(),
        leaves,
        skins,
        hairs,
        display: server.load("fonts/display.ttf"),
        body: server.load("fonts/body.ttf"),
        flash,
        smoke: server.load("textures/smoke.png"),
        usok: server.load("textures/usok.png"),
        flame,
        sabog,
        sabog_low,
        scorch,
        wick,
        hole,
        blob,
        map: server.load("textures/mapa.webp"),
        vignette: server.load("textures/vignette.png"),
        grass,
        wave,
        zone,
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
                    // buong laki ang apoy ng pagsabog: maliit na ang bawat isa sa 64 na larawan nito
                    work.push((p.target.clone(), p.kind, im, half && !p.file.starts_with("sabog") && (p.kind != Kind::Hibla || s.quality == Quality::Low)));
                }
            }
        }
    }
    std::thread::scope(|sc| {
        for (_, kind, im, half) in &mut work {
            sc.spawn(move || crate::bc::process(im, *kind, bc, *half));
        }
    });
    for (h, _, im, _) in work {
        images.insert(&h, im).ok();
        lib.need_mips.retain(|x| x.target != h);
    }
}

/// Nasa unang-tao na layer ang lahat ng nasa ilalim nito.
#[derive(Component)]
pub struct ViewModelRoot;
/// Bahagi ng baril o kamay sa unang-taong view.
#[derive(Component)]
pub struct InHand;
#[derive(Component)]
pub struct Sun;

/// Ipalit ang tunay na materials ayon sa pangalan na galing sa Blender.
pub fn dress(mut commands: Commands, q: Query<(Entity, &GltfMaterialName), Added<GltfMaterialName>>, parents: Query<&ChildOf>, vm: Query<(), With<ViewModelRoot>>, lib: Res<Library>) {
    for (e, name) in &q {
        // sa cars.rs pinipinturahan ang mga sasakyan
        if KOTSE.contains(&name.0.as_str()) {
            continue;
        }
        let mut ec = commands.entity(e);
        match lib.skins.get(name.0.as_str()) {
            Some(h) => { ec.remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(h.clone())); }
            None if lib.hairs.contains_key(name.0.as_str()) => { ec.remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(lib.hairs[name.0.as_str()].clone())); }
            None => { ec.insert(MeshMaterial3d(lib.tinted(&name.0, 0))); }
        }
        if parents.iter_ancestors(e).any(|a| vm.contains(a)) {
            ec.insert((InHand, NotShadowCaster, NoFrustumCulling, bevy::camera::visibility::RenderLayers::layer(crate::ganda::HAND_LAYER)));
        }
        if name.0 == "glass" {
            ec.insert(NotShadowCaster);
        }
    }
}

/// Anino ng araw ayon sa graphics quality.
pub fn sun_quality(s: Res<Settings>, mut sun: Query<(&mut DirectionalLight, &mut CascadeShadowConfig), With<Sun>>, mut last: Local<Option<Quality>>) {
    if *last == Some(s.quality) {
        return;
    }
    for (mut d, mut c) in &mut sun {
        *last = Some(s.quality);
        let (n, far, first) = match s.quality {
            Quality::Low => (1, 38.0, 38.0),
            Quality::Medium => (3, 90.0, 9.0),
            Quality::High => (4, 160.0, 8.0),
            Quality::Ultra => (4, 260.0, 9.0),
        };
        d.shadow_maps_enabled = true;
        *c = CascadeShadowConfigBuilder { num_cascades: n, maximum_distance: far, first_cascade_far_bound: first, overlap_proportion: 0.2, ..default() }.build();
    }
}
