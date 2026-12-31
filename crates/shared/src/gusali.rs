//! Mga gusaling nawawasak kada parte. Ang bawat gusali ay may grid ng tig-1 m na bahagi; ang tinamaan ay nawawala, at ang nawalan ng
//! suporta ay bumabagsak. Parehong kuwenta sa server at client, pero ang server ang nagpapasya.
use crate::world::{Aabb, Surface, World};
use glam::Vec3;
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, Ordering::Relaxed};

/// Mga may-ari na mula rito ay gusali, hindi `marupok`.
pub const GUSALI: u16 = 60000;
/// Mga uri ng gusali at pader na nawawasak kada parte.
pub const WASAKIN: [&str; 18] = ["bahay1", "bahay2", "tindahan", "bodega", "simbahan", "eskwela", "court", "gusali3", "bantayan", "kwartel", "gasolinahan", "radyo", "madali", "betamart", "puregreen", "mangronalds", "beelijins", "pader"];
/// Ibaba ng grid mula sa sahig ng gusali: ang unang patong (pundasyon) ay hindi nawawasak.
const BABA: f32 = 0.8;
/// Kapag ganito na lang kababa ang natitirang haligi at dingding ng isang palapag, guguho ang lahat ng nasa itaas nito.
const TIRA: f32 = 0.42;
/// Pinakamalayong kayang nakalawit mula sa suporta.
const LAWIT: u8 = 4;
/// Lawak ng isang bunton ng guho.
pub const BUNTON: f32 = 2.0;

pub struct Gusali {
    /// Puwesto sa `objects`.
    pub of: u32,
    pub pader: bool,
    pub lo: Vec3,
    pub n: [usize; 3],
    pub min: Vec3,
    pub max: Vec3,
    /// 0 wala, 1 kahoy, 2 bakal, 3 semento.
    pub uri: Vec<u8>,
    /// Nakadikit sa +x (1), +y (2), +z (4).
    kabit: Vec<u8>,
    /// Mga kabit ng nakalawit na bahagi (bubong na may siwang, ilaw) sa pinakamalapit na laman.
    pub(crate) tulay: Vec<(u32, u32)>,
    /// Pinakamalayong kayang layo sa suporta.
    kaya: Vec<u8>,
    /// Bilang ng mga patayong kabit bawat patong.
    haligi: Vec<u32>,
    /// Simula ng mga bit at bunton nito sa `Sira`.
    at: usize,
    bunton: usize,
    pub m: [usize; 2],
}
/// Kalagayan ng mga gusali sa isang room.
pub struct Sira {
    bits: Vec<AtomicU64>,
    ilan: Vec<AtomicU32>,
    kalat: Vec<AtomicU8>,
}
impl Sira {
    pub fn new(list: &[Gusali]) -> Sira {
        let (b, k) = list.last().map_or((0, 0), |g| (g.at + g.uri.len(), g.bunton + g.m[0] * g.m[1]));
        Sira { bits: (0..b.div_ceil(64)).map(|_| AtomicU64::new(0)).collect(), ilan: list.iter().map(|_| AtomicU32::new(0)).collect(), kalat: (0..k).map(|_| AtomicU8::new(0)).collect() }
    }
    pub fn buo(&self) {
        self.bits.iter().for_each(|b| b.store(0, Relaxed));
        self.ilan.iter().for_each(|b| b.store(0, Relaxed));
        self.kalat.iter().for_each(|b| b.store(0, Relaxed));
    }
    fn wala(&self, i: usize) -> bool {
        self.bits[i / 64].load(Relaxed) >> (i % 64) & 1 == 1
    }
}

impl Gusali {
    /// `boxes` ay nasa mundo na; `sahig` = taas ng gusali; `list` = mga nauna.
    pub fn new(of: u32, pader: bool, boxes: &[Aabb], sahig: f32, list: &[Gusali]) -> Gusali {
        let (min, max) = boxes.iter().fold((Vec3::MAX, Vec3::MIN), |a, b| (a.0.min(b.min), a.1.max(b.max)));
        let lo = Vec3::new(min.x - 0.35, sahig - BABA, min.z - 0.35);
        let n = [((max.x - lo.x + 0.05) as usize) + 1, ((max.y - lo.y + 0.05) as usize) + 1, ((max.z - lo.z + 0.05) as usize) + 1];
        let total = n[0] * n[1] * n[2];
        let mut g = Gusali {
            of, pader, lo, n, min, max, uri: vec![0; total], kabit: vec![0; total], tulay: vec![], kaya: vec![0; total], haligi: vec![0; n[1]], m: [n[0].div_ceil(2), n[2].div_ceil(2)],
            at: list.last().map_or(0, |g| g.at + g.uri.len()), bunton: list.last().map_or(0, |g| g.bunton + g.m[0] * g.m[1]),
        };
        // sakop ng laman ng bawat bahagi
        let mut span = vec![(Vec3::MAX, Vec3::MIN); total];
        for b in boxes {
            let (a, z) = (g.cell(b.min + 0.001), g.cell(b.max - 0.001));
            for (x, y, k) in it(a, z) {
                let i = g.id(x, y, k);
                let (p, q) = g.bahagi(x, y, k);
                let (p, q) = (p.max(b.min), q.min(b.max));
                // kapirasong gilid lang: hindi laman
                if (q - p).min_element() < 0.004 { continue }
                span[i] = (span[i].0.min(p), span[i].1.max(q));
                g.uri[i] = g.uri[i].max(match b.surface { Surface::Wood => 1, Surface::Metal => 2, _ => 3 });
            }
        }
        for (x, y, k) in it([0; 3], [n[0] - 1, n[1] - 1, n[2] - 1]) {
            let i = g.id(x, y, k);
            if g.uri[i] == 0 { continue }
            for (ax, q) in [[x + 1, y, k], [x, y + 1, k], [x, y, k + 1]].into_iter().enumerate() {
                if q[ax] >= n[ax] { continue }
                let j = g.id(q[0], q[1], q[2]);
                if g.uri[j] != 0 && span[j].0[ax] - span[i].1[ax] < 0.08 {
                    g.kabit[i] |= 1 << ax;
                    if ax == 1 { g.haligi[y] += 1; }
                }
            }
        }
        // layo sa suporta noong buo pa
        let mut d = g.layo(|_| false, |_| u8::MAX);
        loop {
            // ang hindi abot kahit buo pa ang gusali ay ikabit sa pinakamalapit na abot
            let lone: Vec<usize> = (0..total).filter(|i| g.uri[*i] != 0 && d[*i] == u8::MAX).collect();
            let near: Vec<(i32, usize, usize)> = lone.iter().filter_map(|i| {
                let a = g.xyz(*i);
                it(a.map(|v| v.saturating_sub(3)), [0, 1, 2].map(|k| (a[k] + 3).min(n[k] - 1))).map(|(x, y, z)| (g.id(x, y, z), [x, y, z])).filter(|(j, _)| d[*j] != u8::MAX)
                    .map(|(j, q)| ((0..3).map(|k| (q[k] as i32 - a[k] as i32).pow(2)).sum::<i32>(), *i, j)).min()
            }).collect();
            let Some(least) = near.iter().map(|x| x.0).min() else { break };
            g.tulay.extend(near.iter().filter(|x| x.0 == least).map(|x| (x.1 as u32, x.2 as u32)));
            d = g.layo(|_| false, |_| u8::MAX);
        }
        g.kaya = d.iter().map(|d| d.saturating_add(2).max(LAWIT)).collect();
        g
    }
    pub fn id(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.n[0] * (y + self.n[1] * z)
    }
    pub fn xyz(&self, i: usize) -> [usize; 3] {
        [i % self.n[0], i / self.n[0] % self.n[1], i / (self.n[0] * self.n[1])]
    }
    fn cell(&self, p: Vec3) -> [usize; 3] {
        let q = p - self.lo;
        [0, 1, 2].map(|k| (q[k].max(0.0) as usize).min(self.n[k] - 1))
    }
    /// Kahon ng isang bahagi.
    pub fn bahagi(&self, x: usize, y: usize, z: usize) -> (Vec3, Vec3) {
        let a = self.lo + Vec3::new(x as f32, y as f32, z as f32);
        (a, a + 1.0)
    }
    pub fn gitna(&self, i: usize) -> Vec3 {
        let [x, y, z] = self.xyz(i);
        self.bahagi(x, y, z).0 + 0.5
    }
    /// Layo ng bawat bahagi sa pinakamalapit na suporta: libre paakyat, may bayad pahalang at pababa. Hindi dumadaan sa lampas sa `kaya`.
    fn layo(&self, gone: impl Fn(usize) -> bool, kaya: impl Fn(usize) -> u8) -> Vec<u8> {
        let mut d = vec![u8::MAX; self.uri.len()];
        let mut todo: Vec<Vec<usize>> = vec![vec![]; 2];
        for (x, y, z) in it([0; 3], [self.n[0] - 1, 0, self.n[2] - 1]) {
            let i = self.id(x, y, z);
            if self.uri[i] != 0 {
                d[i] = 0;
                todo[0].push(i);
            }
        }
        let step = [1, self.n[0], self.n[0] * self.n[1]];
        let mut k = 0;
        while k < todo.len() {
            while let Some(i) = todo[k].pop() {
                if d[i] as usize != k { continue }
                for (ax, s) in step.into_iter().enumerate() {
                    let up = (self.kabit[i] >> ax & 1 == 1).then(|| i + s);
                    let down = (i >= s && self.kabit[i - s] >> ax & 1 == 1).then(|| i - s);
                    for (j, cost) in [(up, (ax != 1) as usize), (down, 1)] {
                        let Some(j) = j else { continue };
                        let c = k + cost;
                        if c < d[j] as usize && c < 250 && !gone(j) && c <= kaya(j) as usize {
                            d[j] = c as u8;
                            if todo.len() <= c { todo.resize(c + 1, vec![]); }
                            todo[c].push(j);
                        }
                    }
                }
                for (a, b) in &self.tulay {
                    let (a, b) = (*a as usize, *b as usize);
                    let j = if a == i { b } else if b == i { a } else { continue };
                    if k < d[j] as usize && !gone(j) && k <= kaya(j) as usize {
                        d[j] = k as u8;
                        todo[k].push(j);
                    }
                }
            }
            k += 1;
        }
        d
    }
}
fn it(a: [usize; 3], b: [usize; 3]) -> impl Iterator<Item = (usize, usize, usize)> {
    (a[2]..=b[2]).flat_map(move |z| (a[1]..=b[1]).flat_map(move |y| (a[0]..=b[0]).map(move |x| (x, y, z))))
}
/// Pagsamahin ang magkakasunod na numero: (simula, ilan).
pub fn hanay(list: &[u16]) -> Vec<(u16, u8)> {
    let mut v: Vec<u16> = list.to_vec();
    v.sort_unstable();
    let mut out: Vec<(u16, u8)> = vec![];
    for i in v {
        match out.last_mut() {
            Some((a, n)) if *a + *n as u16 == i && *n < 255 => *n += 1,
            _ => out.push((i, 1)),
        }
    }
    out
}
pub fn kalas(list: &[(u16, u8)]) -> impl Iterator<Item = u16> + '_ {
    list.iter().flat_map(|(a, n)| (0..*n as u16).map(move |k| a.saturating_add(k)))
}

impl World {
    /// Mga saradong silid ngayon: hindi kasama ang mga gusaling malaki na ang sira.
    pub fn mga_silid(&self) -> Vec<(Vec3, Vec3)> {
        let open: Vec<u32> = (0..self.gusali.len()).filter(|g| self.may_butas(*g) && self.sira_na(*g) > 0.22).map(|g| self.gusali[g].of).collect();
        self.rooms(|o| open.contains(&(o as u32)))
    }
    pub fn buo_gusali(&self) {
        self.sira.buo();
    }
    pub fn wala_na(&self, g: usize, i: usize) -> bool {
        self.sira.wala(self.gusali[g].at + i)
    }
    /// May nawasak na ba sa gusaling ito?
    pub fn may_butas(&self, g: usize) -> bool {
        self.sira.ilan[g].load(Relaxed) > 0
    }
    /// Gaanong bahagi ng gusali ang wala na (0 hanggang 1).
    pub fn sira_na(&self, g: usize) -> f32 {
        let b = &self.gusali[g];
        self.sira.ilan[g].load(Relaxed) as f32 / b.uri.iter().enumerate().filter(|(i, u)| **u != 0 && b.xyz(*i)[1] > 0).count().max(1) as f32
    }
    /// Mga gusaling sumasagi sa lugar na ito.
    pub fn mga_gusali(&self, min: Vec3, max: Vec3) -> Vec<usize> {
        let mut out: Vec<usize> = vec![];
        self.bgrid_sa(min, max, |g| if !out.contains(&(g as usize)) { out.push(g as usize) });
        out.retain(|g| { let b = &self.gusali[*g]; b.min.cmplt(max).all() && b.max.cmpgt(min).all() });
        out
    }
    /// Alisin ang mga bahaging ito; ibinabalik ang mga talagang naalis.
    pub fn alisin(&self, g: usize, list: impl Iterator<Item = u16>) -> Vec<u16> {
        let b = &self.gusali[g];
        let out: Vec<u16> = list.filter(|i| {
            let i = *i as usize;
            i < b.uri.len() && b.uri[i] != 0 && b.xyz(i)[1] > 0 && self.sira.bits[(b.at + i) / 64].fetch_or(1 << ((b.at + i) % 64), Relaxed) >> ((b.at + i) % 64) & 1 == 0
        }).collect();
        if !out.is_empty() {
            self.sira.ilan[g].fetch_add(out.len() as u32, Relaxed);
            self.bunton(g);
        }
        out
    }
    /// Lahat ng wala na sa gusaling ito.
    pub fn mga_wala(&self, g: usize) -> Vec<u16> {
        (0..self.gusali[g].uri.len()).filter(|i| self.wala_na(g, *i)).map(|i| i as u16).collect()
    }
    /// Mga bahaging maaabot ng pagsabog. Hindi pantay ang gilid; mas malawak sa kahoy at yero.
    pub fn abot(&self, g: usize, at: Vec3, r: f32) -> Vec<u16> {
        let b = &self.gusali[g];
        let (a, z) = (b.cell(at - r - 0.8), b.cell(at + r + 0.8));
        it(a, z).filter_map(|(x, y, k)| {
            let i = b.id(x, y, k);
            if b.uri[i] == 0 || y == 0 || self.wala_na(g, i) { return None }
            let (p, q) = b.bahagi(x, y, k);
            let h = ((i as u32).wrapping_mul(2654435761) >> 16 & 255) as f32 / 255.0 - 0.5;
            let r = r * if b.uri[i] == 3 { 1.0 } else { 1.3 };
            (at.distance((p + q) * 0.5) < r + h * 0.5 || at.distance(at.clamp(p, q)) < 0.25 && r > 0.6).then_some(i as u16)
        }).collect()
    }
    /// Mga bahaging sumasagi sa kahong ito (sasakyang dumadaan).
    pub fn sagi(&self, g: usize, min: Vec3, max: Vec3) -> Vec<u16> {
        let b = &self.gusali[g];
        if !(b.min.cmplt(max).all() && b.max.cmpgt(min).all()) { return vec![] }
        it(b.cell(min), b.cell(max)).filter(|(x, y, k)| { let (p, q) = b.bahagi(*x, *y, *k); *y > 0 && p.cmplt(max).all() && q.cmpgt(min).all() }).map(|(x, y, k)| b.id(x, y, k)).filter(|i| b.uri[*i] != 0 && !self.wala_na(g, *i)).map(|i| i as u16).collect()
    }
    /// Mga bahaging wala nang suporta ngayon. Hindi pa inaalis.
    pub fn babagsak(&self, g: usize) -> Vec<u16> {
        let b = &self.gusali[g];
        if !self.may_butas(g) { return vec![] }
        let live = |i: usize| b.uri[i] != 0 && !self.wala_na(g, i);
        // naubos na ang isang palapag: lahat ng nasa itaas nito ay sasama
        let mut cut = b.n[1];
        for y in 0..b.n[1] - 1 {
            if b.haligi[y] < 3 { continue }
            let left = it([0, y, 0], [b.n[0] - 1, y, b.n[2] - 1]).filter(|(x, y, z)| { let i = b.id(*x, *y, *z); b.kabit[i] & 2 != 0 && live(i) && live(i + b.n[0]) }).count();
            if (left as f32) < b.haligi[y] as f32 * TIRA && !b.pader {
                cut = y + 1;
                break;
            }
        }
        let d = b.layo(|i| !live(i) || b.xyz(i)[1] >= cut, |i| b.kaya[i]);
        (0..b.uri.len()).filter(|i| live(*i) && d[*i] == u8::MAX && b.xyz(*i)[1] > 0).map(|i| i as u16).collect()
    }
    /// Taas ng guho sa lupa, ayon sa dami ng nawala sa itaas ng bawat 2 m na parisukat.
    fn bunton(&self, g: usize) {
        let b = &self.gusali[g];
        let [mx, mz] = b.m;
        let mut h = vec![0.0f32; mx * mz];
        for (x, y, z) in it([0, 1, 0], [b.n[0] - 1, b.n[1] - 1, b.n[2] - 1]) {
            let i = b.id(x, y, z);
            if b.uri[i] != 0 && self.wala_na(g, i) {
                h[z / 2 * mx + x / 2] += if b.uri[i] == 3 { 0.075 } else { 0.04 };
            }
        }
        for v in &mut h { *v = (*v - 0.22).clamp(0.0, 1.15); }
        // dahan-dahang tumataas mula sa gilid, kaya naaakyat
        for _ in 0..4 {
            for z in 0..mz {
                for x in 0..mx {
                    let q = |a: i32, c: i32| if a < 0 || c < 0 || a >= mx as i32 || c >= mz as i32 { 0.0 } else { h[c as usize * mx + a as usize] };
                    let (a, c) = (x as i32, z as i32);
                    let near = q(a - 1, c).min(q(a + 1, c)).min(q(a, c - 1)).min(q(a, c + 1));
                    h[z * mx + x] = h[z * mx + x].min(near + 0.36);
                }
            }
        }
        for (k, v) in h.into_iter().enumerate() {
            self.sira.kalat[b.bunton + k].store(if v < 0.12 { 0 } else { (v * 100.0) as u8 }, Relaxed);
        }
    }
    /// Mga bunton ng guho: kahon ng bawat isa.
    pub fn mga_bunton(&self, g: usize) -> impl Iterator<Item = Aabb> + '_ {
        let b = &self.gusali[g];
        let y = b.lo.y + BABA + 0.12;
        (0..b.m[0] * b.m[1]).filter_map(move |k| {
            let h = self.sira.kalat[b.bunton + k].load(Relaxed);
            let p = Vec3::new(b.lo.x + (k % b.m[0]) as f32 * BUNTON, b.lo.y, b.lo.z + (k / b.m[0]) as f32 * BUNTON);
            (h > 0).then(|| Aabb { min: p, max: Vec3::new((p.x + BUNTON).min(b.max.x + 0.4), y + h as f32 / 100.0, (p.z + BUNTON).min(b.max.z + 0.4)), shoot_through: false, surface: Surface::Concrete })
        })
    }
    /// Mga natitirang piraso ng isang kahon ng gusali sa loob ng lugar na ito.
    pub(crate) fn piraso(&self, g: usize, k: &Aabb, min: Vec3, max: Vec3, mut f: impl FnMut(&Aabb)) {
        let b = &self.gusali[g];
        let (p, q) = (k.min.max(min - 0.02), k.max.min(max + 0.02));
        if p.cmpgt(q).any() { return }
        for (x, y, z) in it(b.cell(p), b.cell(q)) {
            if self.wala_na(g, b.id(x, y, z)) { continue }
            let (mut a, mut c) = b.bahagi(x, y, z);
            // ang mga nasa dulo ng grid ay sumasakop hanggang sa labas
            for (ax, v) in [x, y, z].into_iter().enumerate() {
                if v == 0 { a[ax] = f32::MIN; }
                if v + 1 == b.n[ax] { c[ax] = f32::MAX; }
            }
            let s = Aabb { min: k.min.max(a), max: k.max.min(c), ..*k };
            if s.min.cmplt(s.max).all() { f(&s); }
        }
    }
    /// Unang natitirang piraso ng kahong ito na tatamaan ng sinag sa pagitan ng `t0` at `t1`: layo, at axis kung sa loob ng butas tumama.
    pub(crate) fn sinag(&self, g: usize, o: Vec3, d: Vec3, t0: f32, t1: f32) -> Option<(f32, Option<usize>)> {
        let b = &self.gusali[g];
        let mut t = t0.max(0.0);
        let mut c = b.cell(o + d * (t + 0.0005));
        let mut ax = None;
        loop {
            if !self.wala_na(g, b.id(c[0], c[1], c[2])) {
                // nagsimula sa loob ng buong piraso: gaya ng dati, hindi binibilang
                return (t0 >= 0.0 || t > 0.0).then_some((t, ax));
            }
            let (lo, hi) = b.bahagi(c[0], c[1], c[2]);
            let (mut best, mut k) = (f32::MAX, 0);
            for a in 0..3 {
                if d[a].abs() < 1e-7 { continue }
                let e = ((if d[a] > 0.0 { hi[a] } else { lo[a] }) - o[a]) / d[a];
                if e < best { (best, k) = (e, a); }
            }
            if best >= t1 { return None }
            let next = c[k] as i32 + if d[k] > 0.0 { 1 } else { -1 };
            if next < 0 || next >= b.n[k] as i32 { return None }
            c[k] = next as usize;
            (t, ax) = (best.max(t), Some(k));
        }
    }
}
