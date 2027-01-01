//! Ang isla: heightmap, mga gusali at puno. Ang datos ay gawa ng tools/isla/*.py.
use crate::gusali::{GUSALI, Gusali, Sira, WASAKIN};
use glam::Vec3;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
    pub shoot_through: bool,
    pub surface: Surface,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surface {
    Concrete,
    Metal,
    Wood,
    Dirt,
    Water,
}

#[derive(Deserialize)]
struct RawPrefab {
    /// min xyz, max xyz, klase ng ibabaw (letra), tagos ba ang bala
    boxes: Vec<(f32, f32, f32, f32, f32, f32, char, bool)>,
    loot: Vec<[f32; 3]>,
}
#[derive(Deserialize)]
struct RawIsla {
    name: String,
    prefabs: HashMap<String, RawPrefab>,
    /// prefab, x, y, z, ikot (0..3), kulay
    objects: Vec<(String, f32, f32, f32, u8, u8)>,
    pois: Vec<(String, f32, f32, f32)>,
    /// Kable ng kuryente: dalawang bagay sa `objects`, at uri (0 poste-poste, 1 poste-bahay)
    kable: Vec<(u32, u32, u8)>,
    /// Paradahan: uri, x, z, yaw
    cars: Vec<(u8, f32, f32, f32)>,
    arenas: Vec<RawArena>,
    /// Unang bagay sa `objects` na nasa maliliit na mapa.
    una: usize,
}
#[derive(Deserialize)]
struct RawArena {
    name: String,
    x: f32,
    z: f32,
    r: f32,
    spawns: [Vec<[f32; 2]>; 2],
    free: Vec<[f32; 2]>,
    points: [[f32; 2]; 3],
    sites: [[f32; 2]; 2],
}

#[derive(Clone, Debug)]
pub struct Object {
    pub prefab: String,
    pub pos: Vec3,
    pub rot: u8,
    pub tint: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    pub kind: u8,
    pub pos: Vec3,
    pub scale: f32,
    pub yaw: f32,
}
/// Radius ng puno at taas ng bangga bawat uri (0 = walang bangga). Kapareho ng tools/isla/plants.py.
pub const PLANTS: [(&str, f32, f32); 8] =
    [("niyog", 0.17, 7.0), ("mangga", 0.36, 5.0), ("akasya", 0.42, 5.0), ("saging", 0.14, 2.2), ("bato1", 0.0, 0.0), ("bato2", 0.0, 0.0), ("palumpong", 0.0, 0.0), ("kawayan", 0.45, 5.0)];

/// Gilid ng mapa sa metro; ang gitna ay (0, 0).
pub const MAP: f32 = 2048.0;
pub const HM: usize = 1024;
pub const HCELL: f32 = 2.0;
const GCELL: f32 = 8.0;
const GN: usize = 256;
/// Hanggang dito lang lumulubog ang lumalangoy.
pub const SWIM: f32 = -1.25;

/// Ang isla: iisa lang ang datos nito para sa lahat ng room; ang bawat room ay may sariling tala ng mga nasira na.
pub struct World {
    core: Arc<Core>,
    gone: Vec<AtomicU64>,
    pub(crate) sira: Sira,
}
impl std::ops::Deref for World {
    type Target = Core;
    fn deref(&self) -> &Core {
        &self.core
    }
}
/// Puno o magaan na gusaling puwedeng masira. Ang numero nito ay ang puwesto sa `Core::marupok`.
#[derive(Clone, Copy, Debug)]
pub struct Marupok {
    pub tibay: Tibay,
    /// Puwesto sa `plants` kung puno, sa `objects` kung hindi.
    pub of: u32,
    pub min: Vec3,
    pub max: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tibay {
    Saging,
    Niyog,
    Kawayan,
    /// Mangga at akasya.
    Malaki,
    /// Kubo at sari-sari store: gumuguho at nasusunog.
    Kubo,
    /// Bakod, mesa, kahon at bariles.
    Gamit,
    /// Poste ng kuryente at ng ilaw: natutumba nang buo, kasama ang mga kable.
    Poste,
}
impl Tibay {
    pub fn tree(self) -> bool {
        !matches!(self, Tibay::Kubo | Tibay::Gamit | Tibay::Poste)
    }
    /// Pinakamababang bilis (m/s) para masira ng sasakyang ito, at gaanong bahagi ng bilis ang nawawala. None = hindi kaya.
    pub fn banggain(self, k: crate::Ride) -> Option<(f32, f32)> {
        use crate::Ride::*;
        Some(match (k, self) {
            // mabibigat: dumadaan lang
            (Tank | Hukay | Dozer, Tibay::Malaki) => (0.0, 0.16),
            (Tank | Hukay | Dozer, Tibay::Kubo) => (0.0, 0.12),
            (Tank | Hukay | Dozer, _) => (0.0, 0.05),
            (Jeep | Pickup | Trak, Tibay::Saging | Tibay::Gamit) => (0.5, 0.07),
            (Jeep | Pickup | Trak, Tibay::Niyog) => (2.5, 0.24),
            (Jeep | Pickup | Trak, Tibay::Kawayan) => (3.0, 0.28),
            (Jeep | Pickup | Trak, Tibay::Kubo) => (3.0, 0.36),
            (Jeep | Pickup | Trak, Tibay::Malaki) => (5.0, 0.48),
            (Jeep | Pickup | Trak, Tibay::Poste) => (5.0, 0.40),
            (Trike | Ebike, Tibay::Saging | Tibay::Gamit) => (1.5, 0.22),
            (Trike | Ebike, Tibay::Niyog | Tibay::Kawayan) => (5.0, 0.55),
            (Trike | Ebike, Tibay::Kubo) => (6.0, 0.65),
            (Trike | Ebike, Tibay::Malaki | Tibay::Poste) => return None,
            (_, Tibay::Saging) => (3.0, 0.32),
            _ => return None,
        })
    }
}
pub const WALA: u16 = u16::MAX;

pub struct Core {
    pub name: String,
    pub boxes: Vec<Aabb>,
    pub objects: Vec<Object>,
    pub plants: Vec<Plant>,
    pub pois: Vec<(String, Vec3)>,
    pub arenas: Vec<crate::Arena>,
    /// Kinatatayuan ng mga bandila ng Invasion, ayon sa `SUNOD`.
    pub bandila: [Vec3; crate::LUGAR],
    pub loot: Vec<Vec3>,
    pub wires: Vec<(u32, u32, u8)>,
    pub cars: Vec<(crate::Ride, Vec3, f32)>,
    pub h: Vec<f32>,
    /// Sakop ng bawat uri ng gusali (min, max) na wala pang ikot.
    pub extents: HashMap<String, (Vec3, Vec3)>,
    grid: Vec<Vec<u32>>,
    pub marupok: Vec<Marupok>,
    /// May-ari ng bawat kahon sa `marupok`; WALA kung matibay.
    owner: Vec<u16>,
    pub gusali: Vec<Gusali>,
    bgrid: Vec<Vec<u16>>,
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub t: f32,
    pub normal: Vec3,
    pub surface: Surface,
}

const JSON: &str = include_str!("../../../assets/maps/isla.json");
const HEIGHT: &[u8] = include_bytes!("../../../assets/maps/isla_h.z");
const TREES: &[u8] = include_bytes!("../../../assets/maps/isla_t.z");

pub fn turn_box(a: Vec3, b: Vec3, rot: u8) -> (Vec3, Vec3) {
    let r = |v: Vec3| turn_point(v, rot);
    let (p, q) = (r(a), r(b));
    (p.min(q), p.max(q))
}
/// Ikot na 90 degrees sa palibot ng Y (kapareho ng Quat::from_rotation_y(rot * PI/2)).
pub fn turn_point(v: Vec3, rot: u8) -> Vec3 {
    match rot & 3 {
        0 => v,
        1 => Vec3::new(v.z, v.y, -v.x),
        2 => Vec3::new(-v.x, v.y, -v.z),
        _ => Vec3::new(-v.z, v.y, v.x),
    }
}

impl World {
    pub fn isla() -> World {
        let raw: RawIsla = serde_json::from_str(JSON).expect("isla.json");
        let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(HEIGHT).expect("isla_h.z");
        // u16 na may delta coding bawat hilera; 1/100 m, offset na 60 m
        let mut h = Vec::with_capacity(HM * HM);
        for row in bytes.chunks_exact(HM * 2) {
            let mut v = 0u16;
            for c in row.chunks_exact(2) {
                v = v.wrapping_add(u16::from_le_bytes([c[0], c[1]]));
                h.push(v as f32 / 100.0 - 60.0);
            }
        }
        assert_eq!(h.len(), HM * HM);
        let mut w = Core { name: raw.name, marupok: vec![], owner: vec![], gusali: vec![], bgrid: vec![vec![]; GN * GN], boxes: vec![], objects: vec![], plants: vec![], pois: vec![], arenas: vec![], bandila: Default::default(), loot: vec![], wires: raw.kable, cars: vec![], h, extents: HashMap::new(), grid: vec![vec![]; GN * GN] };
        for (n, d) in &raw.prefabs {
            let e = d.boxes.iter().fold((Vec3::MAX, Vec3::MIN), |a, b| (a.0.min(Vec3::new(b.0, b.1, b.2)), a.1.max(Vec3::new(b.3, b.4, b.5))));
            w.extents.insert(n.clone(), e);
        }
        // idagdag sa listahan ng nasisira ang mga kahon mula sa `from`
        let frail = |w: &mut Core, tibay: Tibay, of: usize, from: usize| {
            if from == w.boxes.len() { return }
            let (min, max) = w.boxes[from..].iter().fold((Vec3::MAX, Vec3::MIN), |a, b| (a.0.min(b.min), a.1.max(b.max)));
            w.owner.resize(from, WALA);
            w.owner.resize(w.boxes.len(), w.marupok.len() as u16);
            w.marupok.push(Marupok { tibay, of: of as u32, min, max });
        };
        for (p, x, y, z, rot, tint) in raw.objects {
            let at = Vec3::new(x, y, z);
            let d = &raw.prefabs[&p];
            let from = w.boxes.len();
            for b in &d.boxes {
                let (min, max) = turn_box(Vec3::new(b.0, b.1, b.2), Vec3::new(b.3, b.4, b.5), rot);
                let surface = match b.6 {
                    'm' => Surface::Metal,
                    'w' => Surface::Wood,
                    'd' => Surface::Dirt,
                    _ => Surface::Concrete,
                };
                w.boxes.push(Aabb { min: min + at, max: max + at, shoot_through: b.7, surface });
            }
            // walang gamit na mapupulot sa maliliit na mapa
            if w.objects.len() < raw.una { w.loot.extend(d.loot.iter().map(|l| turn_point(Vec3::from(*l), rot) + at)); }
            let tibay = match p.as_str() {
                "kubo" | "sarisari1" | "sarisari2" => Some(Tibay::Kubo),
                "bakod" | "mesa" | "kahon" | "kahon2" | "bariles" | "bariles2" => Some(Tibay::Gamit),
                "kuryente" | "kuryente2" | "poste" => Some(Tibay::Poste),
                _ => None,
            };
            if let Some(t) = tibay {
                let of = w.objects.len();
                frail(&mut w, t, of, from);
            }
            if WASAKIN.contains(&p.as_str()) {
                let id = GUSALI + w.gusali.len() as u16;
                w.owner.resize(from, WALA);
                w.owner.resize(w.boxes.len(), id);
                let g = Gusali::new(w.objects.len() as u32, p == "pader", &w.boxes[from..], y, &w.gusali);
                for gz in gi(g.min.z - 0.5)..=gi(g.max.z + 0.5) {
                    for gx in gi(g.min.x - 0.5)..=gi(g.max.x + 0.5) {
                        w.bgrid[gz * GN + gx].push(id - GUSALI);
                    }
                }
                w.gusali.push(g);
            }
            w.objects.push(Object { prefab: p, pos: at, rot, tint });
        }
        let t = miniz_oxide::inflate::decompress_to_vec_zlib(TREES).expect("isla_t.z");
        for c in t.chunks_exact(8) {
            let u = |i: usize| u16::from_le_bytes([c[i], c[i + 1]]) as f32 / 65535.0 * MAP - MAP / 2.0;
            let (x, z) = (u(1), u(3));
            let kind = c[0];
            let scale = 0.6 + c[5] as f32 / 255.0 * 0.9;
            let pos = Vec3::new(x, w.height(x, z), z);
            let (_, r, tall) = PLANTS[kind as usize];
            if r > 0.0 {
                let r = r * scale;
                let (from, of) = (w.boxes.len(), w.plants.len());
                w.boxes.push(Aabb { min: pos - Vec3::new(r, 0.5, r), max: pos + Vec3::new(r, tall * scale, r), shoot_through: false, surface: Surface::Wood });
                frail(&mut w, match kind { 0 => Tibay::Niyog, 3 => Tibay::Saging, 7 => Tibay::Kawayan, _ => Tibay::Malaki }, of, from);
            } else if kind == 4 || kind == 5 {
                // mga bato: dalawang magkapatong na kahon
                for (r, y) in [(0.78, 0.55), (0.52, 0.95)] {
                    let r = r * scale * if kind == 4 { 1.9 } else { 1.2 };
                    w.boxes.push(Aabb { min: pos - Vec3::new(r, 0.5, r), max: pos + Vec3::new(r, y * scale * if kind == 4 { 1.5 } else { 0.9 }, r), shoot_through: false, surface: Surface::Concrete });
                }
            }
            w.plants.push(Plant { kind, pos, scale, yaw: c[6] as f32 / 255.0 * std::f32::consts::TAU });
        }
        let at = |w: &Core, p: &[f32; 2]| Vec3::new(p[0], w.height(p[0], p[1]), p[1]);
        w.arenas = raw.arenas.iter().map(|a| crate::Arena {
            name: a.name.clone(), mid: glam::Vec2::new(a.x, a.z), r: a.r, spawns: [0, 1].map(|k| a.spawns[k].iter().map(|p| at(&w, p)).collect()), free: a.free.iter().map(|p| at(&w, p)).collect(),
            points: a.points.map(|p| at(&w, &p)), sites: a.sites.map(|p| at(&w, &p)),
        }).collect();
        w.pois = raw.pois.into_iter().map(|(n, x, y, z)| (n, Vec3::new(x, y, z))).collect();
        w.cars = raw.cars.into_iter().map(|(k, x, z, yaw)| (match k { 0 => crate::Ride::Jeep, 1 => crate::Ride::Trike, 2 => crate::Ride::Motor, 3 => crate::Ride::Scoot, 4 => crate::Ride::Ebike, 6 => crate::Ride::Hukay, 7 => crate::Ride::Dozer, 8 => crate::Ride::Pickup, 9 => crate::Ride::Trak, _ => crate::Ride::Tank }, Vec3::new(x, w.height(x, z), z), yaw)).collect();
        for (i, b) in w.boxes.iter().enumerate() {
            let (a, c) = (gi(b.min.x), gi(b.max.x));
            for gz in gi(b.min.z)..=gi(b.max.z) {
                for gx in a..=c {
                    w.grid[gz * GN + gx].push(i as u32);
                }
            }
        }
        w.owner.resize(w.boxes.len(), WALA);
        assert!(w.marupok.len() < GUSALI as usize && w.gusali.len() < 5000);
        let mut w = World { gone: World::blank(w.marupok.len()), sira: Sira::new(&w.gusali), core: Arc::new(w) };
        let flags = crate::SUNOD.map(|n| w.bukana(w.pois.iter().find(|p| p.0 == n).expect("lugar").1));
        Arc::get_mut(&mut w.core).unwrap().bandila = flags;
        w
    }
    /// Pinakamalapit na patag at walang bubong na puwedeng tayuan ng bandila.
    fn bukana(&self, p: Vec3) -> Vec3 {
        for k in 0..2400 {
            // paikot palabas, pantay ang layo ng mga sinusubok
            let (r, a) = ((k as f32).sqrt() * 1.3, k as f32 * 2.399963);
            let (x, z) = (p.x + r * a.cos(), p.z + r * a.sin());
            let y = self.height(x, z);
            let flat = (0..8).all(|i| { let a = i as f32 * 0.7854; (self.height(x + 3.5 * a.cos(), z + 3.5 * a.sin()) - y).abs() < 0.55 });
            let at = Vec3::new(x, y, z);
            if y > 0.8 && flat && !self.overlaps(at + Vec3::new(-2.4, 0.4, -2.4), at + Vec3::new(2.4, 14.0, 2.4)) {
                return at;
            }
        }
        p
    }
    fn blank(n: usize) -> Vec<AtomicU64> {
        (0..n.div_ceil(64)).map(|_| AtomicU64::new(0)).collect()
    }
    /// Kaparehong isla na buo pa ang lahat; hindi kinokopya ang datos.
    pub fn fork(&self) -> World {
        World { core: self.core.clone(), gone: World::blank(self.core.marupok.len()), sira: Sira::new(&self.core.gusali) }
    }
    pub fn is_gone(&self, id: u16) -> bool {
        self.gone.get(id as usize / 64).is_some_and(|g| g.load(Relaxed) >> (id % 64) & 1 == 1)
    }
    /// Sirain; false kung wala na ito o walang ganito.
    pub fn sira(&self, id: u16) -> bool {
        (id as usize) < self.marupok.len() && self.gone[id as usize / 64].fetch_or(1 << (id % 64), Relaxed) >> (id % 64) & 1 == 0
    }
    /// Ibalik sa buo ang lahat.
    pub fn buo(&self) {
        self.gone.iter().for_each(|g| g.store(0, Relaxed));
        self.sira.buo();
    }
    fn live(&self, i: u32) -> bool {
        let o = self.owner[i as usize];
        o >= GUSALI || !self.is_gone(o)
    }
    pub(crate) fn bgrid_sa(&self, min: Vec3, max: Vec3, mut f: impl FnMut(u16)) {
        for gz in gi(min.z)..=gi(max.z) {
            for gx in gi(min.x)..=gi(max.x) {
                self.bgrid[gz * GN + gx].iter().for_each(|g| f(*g));
            }
        }
    }
    /// Mga nasisirang bagay na buo pa at sumasagi sa lugar na ito.
    pub fn marurupok(&self, min: Vec3, max: Vec3) -> Vec<u16> {
        let mut out = vec![];
        for gz in gi(min.z)..=gi(max.z) {
            for gx in gi(min.x)..=gi(max.x) {
                for i in &self.grid[gz * GN + gx] {
                    let o = self.owner[*i as usize];
                    if o < GUSALI && !self.is_gone(o) && !out.contains(&o) && overlap(&self.boxes[*i as usize], min, max) {
                        out.push(o);
                    }
                }
            }
        }
        out
    }
}

impl Core {
    /// Pinakamalaking kalahating sukat ng isang uri ng gusali.
    pub fn boxes_of(&self, prefab: &str) -> f32 {
        self.extents.get(prefab).map_or(1.0, |e| ((e.1 - e.0) * 0.5).max_element())
    }
    /// Loob ng mga saradong gusali: gitna at buong sukat.
    pub fn rooms(&self, sira: impl Fn(usize) -> bool) -> Vec<(Vec3, Vec3)> {
        self.objects.iter().enumerate().filter(|o| !sira(o.0)).map(|o| o.1).filter(|o| ["bahay1", "bahay2", "kubo", "tindahan", "bodega", "simbahan", "eskwela", "gusali3", "kwartel"].contains(&o.prefab.as_str())).filter_map(|o| {
            let e = self.extents.get(&o.prefab)?;
            let (a, b) = turn_box(e.0 + Vec3::new(0.5, 0.0, 0.5), e.1 - Vec3::new(0.5, 0.4, 0.5), o.rot);
            Some(((a + b) * 0.5 + o.pos, b - a))
        }).collect()
    }

    /// Taas ng lupa; tatsulok ang interpolation para kapareho ng iginuguhit.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (fx, fz) = ((x + MAP / 2.0) / HCELL, (z + MAP / 2.0) / HCELL);
        let max = (HM - 1) as f32 - 0.001;
        let (fx, fz) = (fx.clamp(0.0, max), fz.clamp(0.0, max));
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let g = |a: usize, b: usize| self.h[b * HM + a];
        let (h00, h11) = (g(i, j), g(i + 1, j + 1));
        if u > v {
            let h10 = g(i + 1, j);
            h00 + (h10 - h00) * u + (h11 - h10) * v
        } else {
            let h01 = g(i, j + 1);
            h00 + (h01 - h00) * v + (h11 - h01) * u
        }
    }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = 1.0;
        Vec3::new(self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)).normalize()
    }

}
impl World {
    /// Tawagin ang `f` sa bawat kahon na maaaring sumagi sa lugar na ito. Maaaring maulit ang isa.
    fn near(&self, min: Vec3, max: Vec3, f: impl FnMut(&Aabb)) {
        self.near_but(min, max, &[], f)
    }
    fn near_but(&self, min: Vec3, max: Vec3, but: &[u16], mut f: impl FnMut(&Aabb)) {
        for gz in gi(min.z)..=gi(max.z) {
            for gx in gi(min.x)..=gi(max.x) {
                for i in &self.grid[gz * GN + gx] {
                    let o = self.owner[*i as usize];
                    if o >= GUSALI && o != WALA {
                        let g = (o - GUSALI) as usize;
                        if self.may_butas(g) { self.piraso(g, &self.boxes[*i as usize], min, max, &mut f); } else { f(&self.boxes[*i as usize]); }
                    } else if self.live(*i) && (but.is_empty() || o == WALA || !but.contains(&o)) {
                        f(&self.boxes[*i as usize]);
                    }
                }
                for g in &self.bgrid[gz * GN + gx] {
                    if self.may_butas(*g as usize) { self.mga_bunton(*g as usize).filter(|b| overlap(b, min - 0.02, max + 0.02)).for_each(|b| f(&b)); }
                }
            }
        }
    }
    pub fn overlaps(&self, min: Vec3, max: Vec3) -> bool {
        let mut hit = false;
        self.near(min, max, |b| hit |= overlap(b, min, max));
        hit
    }
    /// Gaano kalayo dapat itulak (x, z) ang isang patayong bilog para makaalis sa mga kahon.
    pub fn push(&self, c: Vec3, r: f32, y0: f32, y1: f32) -> glam::Vec2 {
        self.push_but(c, r, y0, y1, &[]).0
    }
    /// Gaya ng `push`, pero hindi pinapansin ang mga nasisirang bagay sa `but`. Kasama ang may-ari ng tumulak (WALA kung matibay).
    pub fn push_but(&self, c: Vec3, r: f32, y0: f32, y1: f32, but: &[u16]) -> (glam::Vec2, u16) {
        let (mut best, mut who) = (glam::Vec2::ZERO, WALA);
        let mut one = |b: &Aabb, o: u16| {
            if b.min.y >= y1 || b.max.y <= y0 {
                return;
            }
            let q = glam::Vec2::new(c.x.clamp(b.min.x, b.max.x), c.z.clamp(b.min.z, b.max.z));
            let d = glam::Vec2::new(c.x, c.z) - q;
            let l = d.length();
            let p = if l > 1e-5 {
                if l >= r { return }
                d / l * (r - l)
            } else {
                // nasa loob ang gitna: lumabas sa pinakamalapit na gilid
                let e = [c.x - b.min.x, b.max.x - c.x, c.z - b.min.z, b.max.z - c.z];
                let k = (0..4).min_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap();
                let m = e[k] + r;
                [glam::Vec2::new(-m, 0.0), glam::Vec2::new(m, 0.0), glam::Vec2::new(0.0, -m), glam::Vec2::new(0.0, m)][k]
            };
            if p.length_squared() > best.length_squared() {
                (best, who) = (p, o);
            }
        };
        let (lo, hi) = (Vec3::new(c.x - r, y0, c.z - r), Vec3::new(c.x + r, y1, c.z + r));
        for cell in (gi(lo.z)..=gi(hi.z)).flat_map(|gz| (gi(lo.x)..=gi(hi.x)).map(move |gx| gz * GN + gx)) {
            for i in &self.grid[cell] {
                let o = self.owner[*i as usize];
                if o != WALA && (but.contains(&o) || self.is_gone(o)) {
                    continue;
                }
                let b = &self.boxes[*i as usize];
                if o != WALA && o >= GUSALI && self.may_butas((o - GUSALI) as usize) {
                    self.piraso((o - GUSALI) as usize, b, lo, hi, |b| one(b, o));
                } else {
                    one(b, o);
                }
            }
            for g in &self.bgrid[cell] {
                if self.may_butas(*g as usize) { self.mga_bunton(*g as usize).for_each(|b| one(&b, WALA)); }
            }
        }
        (best, who)
    }
    /// Pinakamataas na matutuntungan na hindi lalampas sa `top`.
    pub fn floor(&self, p: Vec3, r: f32, top: f32) -> f32 {
        self.floor_but(p, r, top, &[])
    }
    /// Gaya ng `floor`, pero hindi pinapansin ang mga nasisirang bagay sa `but`.
    pub fn floor_but(&self, p: Vec3, r: f32, top: f32, but: &[u16]) -> f32 {
        let mut y = self.height(p.x, p.z);
        let (a, b) = (p - Vec3::new(r, 0.0, r), p + Vec3::new(r, 0.0, r));
        self.near_but(a, b, but, |k| {
            if k.min.x < b.x && k.max.x > a.x && k.min.z < b.z && k.max.z > a.z && k.max.y <= top && k.max.y > y {
                y = k.max.y;
            }
        });
        y
    }

    /// Ibabaw na tinatapakan, para sa tunog ng yapak.
    pub fn surface_under(&self, p: Vec3) -> Surface {
        let mut s = Surface::Dirt;
        let g = self.height(p.x, p.z);
        let mut y = g;
        self.near(p - Vec3::splat(0.1), p + Vec3::splat(0.1), |k| {
            if k.min.x < p.x && k.max.x > p.x && k.min.z < p.z && k.max.z > p.z && k.max.y <= p.y + 0.15 && k.max.y > y - 0.02 {
                (y, s) = (k.max.y, k.surface);
            }
        });
        if y < p.y - 0.6 { Surface::Dirt } else { s }
    }

    pub fn raycast(&self, o: Vec3, d: Vec3, max_t: f32, bullets: bool) -> Option<RayHit> {
        let mut best = self.ray_ground(o, d, max_t);
        let mut limit = best.map_or(max_t, |b| b.t);
        // walang eksaktong 0: ang 0 * inf sa gilid ng kahon ay NaN, at nagmumukhang may harang
        let inv = Vec3::from_array(d.to_array().map(|v| if v == 0.0 { 1e12 } else { v.recip() }));
        // lakad sa mga cell ng grid (DDA)
        let (mut gx, mut gz) = (gi(o.x) as i32, gi(o.z) as i32);
        let (sx, sz) = (if d.x > 0.0 { 1 } else { -1 }, if d.z > 0.0 { 1 } else { -1 });
        let edge = |g: i32, s: i32| (g + (s > 0) as i32) as f32 * GCELL - MAP / 2.0;
        let mut tx = if d.x.abs() < 1e-7 { f32::MAX } else { (edge(gx, sx) - o.x) * inv.x };
        let mut tz = if d.z.abs() < 1e-7 { f32::MAX } else { (edge(gz, sz) - o.z) * inv.z };
        let (dx, dz) = ((GCELL * inv.x).abs(), (GCELL * inv.z).abs());
        loop {
            for i in &self.grid[gz as usize * GN + gx as usize] {
                let b = &self.boxes[*i as usize];
                if bullets && b.shoot_through || !self.live(*i) {
                    continue;
                }
                let t0 = (b.min - o) * inv;
                let t1 = (b.max - o) * inv;
                let near = t0.min(t1);
                let far = t0.max(t1);
                let tn = near.max_element();
                let tf = far.min_element();
                let o_ = self.owner[*i as usize];
                if o_ >= GUSALI && o_ != WALA && self.may_butas((o_ - GUSALI) as usize) {
                    // butas-butas na: hanapin ang unang natitirang bahagi
                    if tn > tf || tf < 0.0 || tn >= limit { continue }
                    let Some((t, ax)) = self.sinag((o_ - GUSALI) as usize, o, d, tn, tf).filter(|h| h.0 < limit) else { continue };
                    let ax = ax.unwrap_or(if tn == near.x { 0 } else if tn == near.y { 1 } else { 2 });
                    let mut normal = Vec3::ZERO;
                    normal[ax] = -d[ax].signum();
                    limit = t;
                    best = Some(RayHit { t, normal, surface: b.surface });
                    continue;
                }
                if tn > tf || tn < 0.0 || tn >= limit {
                    continue;
                }
                let normal = if tn == near.x {
                    Vec3::new(-d.x.signum(), 0.0, 0.0)
                } else if tn == near.y {
                    Vec3::new(0.0, -d.y.signum(), 0.0)
                } else {
                    Vec3::new(0.0, 0.0, -d.z.signum())
                };
                limit = tn;
                best = Some(RayHit { t: tn, normal, surface: b.surface });
            }
            for g in &self.bgrid[gz as usize * GN + gx as usize] {
                if !self.may_butas(*g as usize) { continue }
                for b in self.mga_bunton(*g as usize) {
                    let (t0, t1) = ((b.min - o) * inv, (b.max - o) * inv);
                    let (near, far) = (t0.min(t1), t0.max(t1));
                    let tn = near.max_element();
                    if tn > far.min_element() || tn < 0.0 || tn >= limit { continue }
                    let ax = if tn == near.x { 0 } else if tn == near.y { 1 } else { 2 };
                    let mut normal = Vec3::ZERO;
                    normal[ax] = -d[ax].signum();
                    limit = tn;
                    best = Some(RayHit { t: tn, normal, surface: b.surface });
                }
            }
            let t = tx.min(tz);
            if t > limit {
                break;
            }
            if tx < tz {
                gx += sx;
                tx += dx;
            } else {
                gz += sz;
                tz += dz;
            }
            if gx < 0 || gz < 0 || gx >= GN as i32 || gz >= GN as i32 {
                break;
            }
        }
        best
    }

    fn ray_ground(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<RayHit> {
        let below = |t: f32| {
            let p = o + d * t;
            p.y - self.height(p.x, p.z).max(-0.02)
        };
        if below(0.0) < 0.0 {
            return None;
        }
        let mut t = 0.0;
        loop {
            // malayo sa lupa: mas malaking hakbang
            let gap = below(t);
            let step = (gap * 0.55).clamp(0.6, 40.0);
            let n = t + step;
            if below(n.min(max_t)) < 0.0 {
                let (mut a, mut b) = (t, n.min(max_t));
                for _ in 0..12 {
                    let m = (a + b) * 0.5;
                    if below(m) < 0.0 { b = m } else { a = m }
                }
                let p = o + d * b;
                let water = self.height(p.x, p.z) < -0.05;
                return Some(RayHit { t: a, normal: if water { Vec3::Y } else { self.normal(p.x, p.z) }, surface: if water { Surface::Water } else { Surface::Dirt } });
            }
            if n >= max_t || (d.y > 0.0 && (o.y + d.y * n) > 260.0) {
                return None;
            }
            t = n;
        }
    }

    pub fn line_of_sight(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let len = d.length();
        len < 1e-3 || self.raycast(a, d / len, len - 0.01, true).is_none()
    }
}

fn gi(v: f32) -> usize {
    (((v + MAP / 2.0) / GCELL) as i32).clamp(0, GN as i32 - 1) as usize
}

fn overlap(b: &Aabb, min: Vec3, max: Vec3) -> bool {
    b.min.x < max.x && b.max.x > min.x && b.min.y < max.y && b.max.y > min.y && b.min.z < max.z && b.max.z > min.z
}

/// Igalaw ang kahon sa isang axis at ihinto sa unang sagabal. Ibinabalik kung may tinamaan.
pub fn move_axis(w: &World, min: &mut Vec3, max: &mut Vec3, axis: usize, delta: f32) -> bool {
    if delta == 0.0 {
        return false;
    }
    const SKIN: f32 = 0.001;
    let mut d = delta;
    let mut hit = false;
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut reach = Vec3::ZERO;
    reach[axis] = delta;
    let (lo, hi) = (min.min(*min + reach) - Vec3::splat(0.01), max.max(*max + reach) + Vec3::splat(0.01));
    let (m, x) = (*min, *max);
    w.near(lo, hi, |bx| {
        if bx.min[a] >= x[a] || bx.max[a] <= m[a] || bx.min[b] >= x[b] || bx.max[b] <= m[b] {
            return;
        }
        if delta > 0.0 {
            let gap = bx.min[axis] - x[axis];
            if gap >= -SKIN && gap - SKIN < d {
                d = (gap - SKIN).max(0.0);
                hit = true;
            }
        } else {
            let gap = bx.max[axis] - m[axis];
            if gap <= SKIN && gap + SKIN > d {
                d = (gap + SKIN).min(0.0);
                hit = true;
            }
        }
    });
    min[axis] += d;
    max[axis] += d;
    hit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RADIUS, STAND_H, STEP_UP};
    /// Lakarin ang bawat gusali mula sa labas nang hindi tumatalon: mararating ba ang bawat gamit at bawat palapag?
    #[test]
    fn every_room_can_be_walked_into() {
        let raw: RawIsla = serde_json::from_str(JSON).unwrap();
        let mut names: Vec<_> = raw.prefabs.keys().cloned().collect();
        names.sort();
        let mut bad = vec![];
        for n in names {
            let d = &raw.prefabs[&n];
            if d.loot.is_empty() {
                continue;
            }
            let bx: Vec<(Vec3, Vec3)> = d.boxes.iter().map(|b| (Vec3::new(b.0, b.1, b.2), Vec3::new(b.3, b.4, b.5))).collect();
            let (lo, hi) = bx.iter().fold((Vec3::MAX, Vec3::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
            const S: f32 = 0.10;
            let r = RADIUS - 0.03;
            let clear = |x: f32, z: f32, y: f32| !bx.iter().any(|b| b.0.x < x + r && b.1.x > x - r && b.0.z < z + r && b.1.z > z - r && b.0.y < y + STAND_H && b.1.y > y + 0.03);
            // pinakamataas na tutuntungan na abot ng hakbang
            let floor = |x: f32, z: f32, y: f32| bx.iter().filter(|b| b.0.x < x + r && b.1.x > x - r && b.0.z < z + r && b.1.z > z - r && b.1.y <= y + STEP_UP).map(|b| b.1.y).fold(0.0f32, f32::max);
            let (x0, z0) = (lo.x - 1.5, lo.z - 1.5);
            let (nx, nz) = (((hi.x - lo.x + 3.0) / S) as i32, ((hi.z - lo.z + 3.0) / S) as i32);
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![(0i32, 0i32, 0.0f32)];
            seen.insert((0, 0, 0));
            while let Some((i, k, y)) = todo.pop() {
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (i, k) = (i + a, k + b);
                    if i < 0 || k < 0 || i >= nx || k >= nz {
                        continue;
                    }
                    let (x, z) = (x0 + i as f32 * S, z0 + k as f32 * S);
                    let f = floor(x, z, y);
                    if y - f > 0.7 || !clear(x, z, f) || !seen.insert((i, k, (f * 20.0) as i32)) {
                        continue;
                    }
                    todo.push((i, k, f));
                }
            }
            for l in &d.loot {
                let ok = seen.iter().any(|(i, k, y)| { let p = Vec3::new(x0 + *i as f32 * S, *y as f32 / 20.0, z0 + *k as f32 * S); (p.x - l[0]).hypot(p.z - l[2]) < 0.9 && (p.y - l[1]).abs() < 1.1 });
                // mga bubong at entabladong inaakyat o binabagsakan talaga
                let climb = matches!((n.as_str(), l[1] > 0.9), ("court" | "gasolinahan" | "pantalan" | "radyo", true));
                if !ok && !climb {
                    bad.push(format!("{n} {l:?}"));
                }
            }
        }
        println!("hindi mararating nang naglalakad: {bad:#?}");
        assert!(bad.is_empty(), "{bad:?}");
    }

    fn hanapin(w: &World, n: &str) -> usize {
        w.gusali.iter().position(|g| w.objects[g.of as usize].prefab == n).unwrap()
    }
    /// Sirain at pabagsakin gaya ng server; ibinabalik ang bilang ng tinamaan at ng gumuho.
    fn putok(w: &World, g: usize, at: Vec3, r: f32) -> (usize, usize) {
        let a = w.alisin(g, w.abot(g, at, r).into_iter()).len();
        let f = w.babagsak(g);
        (a, w.alisin(g, f.into_iter()).len())
    }
    #[test]
    fn whole_buildings_stand_and_holes_go_through() {
        let w = World::isla();
        assert!(w.gusali.len() > 200, "{}", w.gusali.len());
        let mut seen = std::collections::HashSet::new();
        for (g, b) in w.gusali.iter().enumerate() {
            let name = &w.objects[b.of as usize].prefab;
            if !seen.insert(name.clone()) { continue }
            let all = b.uri.iter().filter(|u| **u != 0).count();
            // isang bahagi lang ang alisin sa gitna ng dingding: walang gaanong babagsak
            let top = (0..b.uri.len()).filter(|i| b.uri[*i] != 0).max_by_key(|i| b.xyz(*i)[1]).unwrap();
            w.alisin(g, std::iter::once(top as u16));
            let f = w.babagsak(g).len();
            println!("{name:12} grid {:?} laman {all} bumagsak {f} tulay {}", b.n, b.tulay.len());
            assert!(f <= 3 + all / 50, "{name}: {f} sa {all} ang bumagsak nang walang dahilan");
        }
        w.buo();
        // bala: tumatama sa pader, at lumulusot sa butas
        let g = hanapin(&w, "bahay1");
        let b = &w.gusali[g];
        let mid = (b.min + b.max) * 0.5;
        let y = w.objects[b.of as usize].pos.y + 1.1;
        let (from, hit) = (0..40).map(|k| Vec3::new(b.min.x - 3.0, y, b.min.z + 0.5 + k as f32 * 0.2)).find_map(|f| w.raycast(f, Vec3::X, 5.0, false).map(|h| (f, h))).unwrap();
        let at = from + Vec3::X * hit.t;
        putok(&w, g, at, 1.6);
        let again = w.raycast(from, Vec3::X, 30.0, false);
        assert!(again.is_none_or(|h| h.t > hit.t + 0.8), "{hit:?} {again:?}");
        // iba pang dako ng bahay: buo pa
        assert!(w.sira_na(g) < 0.4 && b.max.x - mid.x > 3.0);
    }
    #[test]
    fn losing_the_ground_floor_brings_the_house_down() {
        for name in ["bahay1", "bahay2", "gusali3", "tindahan", "eskwela"] {
            let w = World::isla();
            let g = hanapin(&w, name);
            let b = &w.gusali[g];
            let floor = w.objects[b.of as usize].pos.y;
            // unang putok: bahagi lang ang mawawala
            let c = Vec3::new(b.min.x + 0.6, floor + 1.0, b.min.z + 0.6);
            let one = putok(&w, g, c, 2.4);
            let after = w.sira_na(g);
            println!("{name}: sulok {one:?} = {after:.2}");
            assert!(one.0 > 4 && after < 0.55, "{name} {after}");
            // ikot sa buong palibot
            let mut n = 1;
            'all: for k in 0..60 {
                let t = k as f32 / 60.0 * 4.0;
                let (sx, sz) = match t as i32 { 0 => (t, 0.0), 1 => (1.0, t - 1.0), 2 => (3.0 - t, 1.0), _ => (0.0, 4.0 - t) };
                let p = Vec3::new(b.min.x + (b.max.x - b.min.x) * sx, floor + 1.0, b.min.z + (b.max.z - b.min.z) * sz);
                if w.abot(g, p, 0.8).is_empty() { continue }
                putok(&w, g, p, 2.4);
                n += 1;
                if w.sira_na(g) > 0.8 { break 'all }
            }
            println!("{name}: gumuho pagkatapos ng {n} putok, sira {:.2}, bunton {}", w.sira_na(g), w.mga_bunton(g).count());
            assert!(w.sira_na(g) > if name == "eskwela" { 0.3 } else { 0.8 }, "{name} {}", w.sira_na(g));
            assert!(w.mga_bunton(g).count() > 3);
            w.buo();
            assert!(!w.may_butas(g) && w.mga_bunton(g).count() == 0);
        }
    }
    #[test]
    fn a_shell_on_the_roof_breaks_only_that_part() {
        let w = World::isla();
        for name in ["bahay2", "gusali3", "puregreen"] {
            let g = hanapin(&w, name);
            let b = &w.gusali[g];
            let p = Vec3::new(b.min.x + (b.max.x - b.min.x) * 0.3, b.max.y + 2.0, b.min.z + (b.max.z - b.min.z) * 0.3);
            let h = w.raycast(p, Vec3::NEG_Y, 30.0, false).unwrap();
            let at = p + Vec3::NEG_Y * h.t;
            let r = putok(&w, g, at, 2.0);
            println!("{name}: bubong {r:?} sira {:.2}", w.sira_na(g));
            assert!(r.0 > 2 && w.sira_na(g) < 0.25);
            // nakikita na ang loob mula sa itaas
            let q = w.raycast(p, Vec3::NEG_Y, 30.0, false).unwrap();
            assert!(q.t > h.t + 0.5, "{name} {} {}", h.t, q.t);
        }
    }
}
