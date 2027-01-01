//! Daanan ng bots: malawak na ruta sa 4 m na grid, at pinong ruta (0.5 m) sa paligid at loob ng bahay.
use shared::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::{Arc, OnceLock, atomic::{AtomicU32, Ordering}};


const CELL: f32 = 0.5;
const CH: i32 = 64;
const BLOCK: i16 = i16::MAX;
const WIDE: f32 = 4.0;
const WN: i32 = (MAP / WIDE) as i32;

/// Ilang bloke ng pinong grid sa bawat gilid ng mapa.
const BN: i32 = (MAP / CELL) as i32 / CH;
/// Hindi pa nakukuwenta ang cell na ito.
const UNKNOWN: u32 = u32::MAX;

/// Bahaging hindi nagbabago at iisa para sa lahat ng rooms. Kinukuwenta lang kapag kailangan, at walang lock:
/// pareho ang lalabas kahit sabay itong kuwentahin ng dalawang thread.
pub struct Grid {
    /// Halaga ng pagdaan sa bawat 4 m na parisukat (0 = bawal).
    wide: Vec<u8>,
    fine: Vec<OnceLock<Box<[AtomicU32]>>>,
}
pub struct Nav {
    g: Arc<Grid>,
    // gamit nang paulit-ulit para hindi laging nag-aallocate: (halaga, pinanggalingan, taas, tatak)
    big: Vec<(u32, i32, u32)>,
    small: Vec<(u32, i32, i16, u32)>,
    stamp: u32,
    /// Segundo at bilang ng route at local (para sa pagsukat).
    pub spent: [f32; 4],
}
/// Usog sa loob ng cell, para magkasya sa makitid na pinto.
const SHIFT: [(f32, f32); 9] = [(0.0, 0.0), (0.12, 0.0), (-0.12, 0.0), (0.0, 0.12), (0.0, -0.12), (0.24, 0.0), (-0.24, 0.0), (0.0, 0.24), (0.0, -0.24)];
const WIN: i32 = 84;
const WW: i32 = WIN * 2 + 1;

fn wi(v: f32) -> i32 {
    (((v + MAP / 2.0) / WIDE) as i32).clamp(0, WN - 1)
}
fn wpos(i: i32, w: &World) -> Vec3 {
    let (x, z) = (((i % WN) as f32 + 0.5) * WIDE - MAP / 2.0, ((i / WN) as f32 + 0.5) * WIDE - MAP / 2.0);
    Vec3::new(x, w.height(x, z), z)
}

impl Grid {
    pub fn new(w: &World) -> Grid {
        let mut wide = vec![0u8; (WN * WN) as usize];
        for i in 0..WN * WN {
            let p = wpos(i, w);
            if p.y < -0.9 {
                continue;
            }
            let n = w.normal(p.x, p.z).y;
            if n < 0.70 {
                continue;
            }
            // gaano karami ang sagabal sa parisukat na ito
            let mut free = 0;
            for (dx, dz) in [(-1.3, -1.3), (1.3, -1.3), (-1.3, 1.3), (1.3, 1.3), (0.0, 0.0)] {
                let q = Vec3::new(p.x + dx, w.height(p.x + dx, p.z + dz), p.z + dz);
                free += !w.overlaps(q + Vec3::new(-0.4, 0.5, -0.4), q + Vec3::new(0.4, 1.8, 0.4)) as u8;
            }
            if free >= 3 {
                wide[i as usize] = 10 + (5 - free) * 6 + ((1.0 - n) * 40.0) as u8 + if p.y < 0.0 { 14 } else { 0 };
            }
        }
        Grid { wide, fine: (0..BN * BN).map(|_| OnceLock::new()).collect() }
    }
}
impl Nav {
    pub fn new(w: &World) -> Nav {
        Nav::with(Arc::new(Grid::new(w)))
    }
    pub fn with(g: Arc<Grid>) -> Nav {
        Nav { g, big: vec![(0, 0, 0); (WN * WN) as usize], small: vec![(0, 0, 0, 0); (WW * WW) as usize], stamp: 0, spent: [0.0; 4] }
    }

    pub fn cell(&mut self, w: &World, x: i32, z: i32) -> (i16, u8) {
        let half = (MAP / CELL) as i32 / 2;
        let (gx, gz) = (x + half, z + half);
        if gx < 0 || gz < 0 || gx >= BN * CH || gz >= BN * CH {
            return (BLOCK, 0);
        }
        let block = self.g.fine[(gz / CH * BN + gx / CH) as usize].get_or_init(|| (0..CH * CH).map(|_| AtomicU32::new(UNKNOWN)).collect());
        let c = &block[(gz % CH * CH + gx % CH) as usize];
        let v = c.load(Ordering::Relaxed);
        if v != UNKNOWN {
            return ((v >> 16) as u16 as i16, v as u8);
        }
        let mut out = (BLOCK, 0u8);
        let r = RADIUS + 0.03;
        for (n, (dx, dz)) in SHIFT.iter().enumerate() {
            let p = Vec3::new((x as f32 + 0.5) * CELL + dx, 0.0, (z as f32 + 0.5) * CELL + dz);
            let g = w.height(p.x, p.z);
            let y = w.floor(p, RADIUS, g + 1.35);
            if y < -1.0 || (y < g + 0.05 && w.normal(p.x, p.z).y < 0.64) {
                break;
            }
            if !w.overlaps(Vec3::new(p.x - r, y + 0.05, p.z - r), Vec3::new(p.x + r, y + STAND_H, p.z + r)) {
                out = (((y * 50.0) as i16).max(-900), n as u8);
                break;
            }
        }
        c.store((out.0 as u16 as u32) << 16 | out.1 as u32, Ordering::Relaxed);
        out
    }
    /// Nasa bubong o itaas na palapag: hindi abot ng grid.
    pub fn above(&mut self, w: &World, p: Vec3) -> bool {
        let g = w.height(p.x, p.z);
        p.y > g + 1.6
    }
    pub fn walkable(&mut self, w: &World, p: Vec3) -> bool {
        let c = self.cell(w, (p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32).0;
        c != BLOCK && (c as f32 / 50.0 - p.y).abs() < 1.2
    }

    /// Malawak na ruta; naka-reverse para `pop()` lang.
    pub fn route(&mut self, w: &World, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let t = std::time::Instant::now();
        let r = self.route_(w, from, to);
        self.spent[0] += t.elapsed().as_secs_f32();
        self.spent[1] += 1.0;
        r
    }
    pub fn local(&mut self, w: &World, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let t = std::time::Instant::now();
        let r = self.local_(w, from, to);
        self.spent[2] += t.elapsed().as_secs_f32();
        self.spent[3] += 1.0;
        r
    }
    /// Mga 4 m na parisukat na nalalakad mula rito sa loob ng layong ito, at ang haba ng lakad (m).
    pub fn abot(&mut self, w: &World, from: Vec3, r: f32) -> Vec<(Vec3, f32)> {
        let s = wi(from.z) * WN + wi(from.x);
        self.stamp += 1;
        let st = self.stamp;
        self.big[s as usize] = (0, -1, st);
        let mut out = vec![];
        let mut q = std::collections::VecDeque::from([s]);
        while let Some(c) = q.pop_front() {
            let p = wpos(c, w);
            let d = self.big[c as usize].0;
            if self.g.wide[c as usize] > 0 { out.push((p, d as f32 * WIDE)); }
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (c % WN + dx, c / WN + dz);
                if a < 0 || b < 0 || a >= WN || b >= WN { continue }
                let k = b * WN + a;
                let n = wpos(k, w);
                if self.g.wide[k as usize] == 0 || self.big[k as usize].2 == st || Vec2::new(n.x - from.x, n.z - from.z).length() > r { continue }
                self.big[k as usize] = (d + 1, c, st);
                q.push_back(k);
            }
        }
        out
    }
    fn route_(&mut self, w: &World, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let near = |p: Vec3| {
            let (x, z) = (wi(p.x), wi(p.z));
            for r in 0..12i32 {
                for dz in -r..=r {
                    for dx in -r..=r {
                        if dx.abs().max(dz.abs()) == r {
                            let (a, b) = (x + dx, z + dz);
                            if a >= 0 && b >= 0 && a < WN && b < WN && self.g.wide[(b * WN + a) as usize] > 0 {
                                return b * WN + a;
                            }
                        }
                    }
                }
            }
            z * WN + x
        };
        let (s, g) = (near(from), near(to));
        let est = |c: i32| {
            let (dx, dz) = ((c % WN - g % WN).unsigned_abs(), (c / WN - g / WN).unsigned_abs());
            10 * dx.max(dz) + 4 * dx.min(dz)
        };
        self.stamp += 1;
        let st = self.stamp;
        self.big[s as usize] = (0, -1, st);
        let mut open = BinaryHeap::from([(Reverse(est(s)), s)]);
        let mut n = 0;
        while let Some((Reverse(f), c)) = open.pop() {
            let base = self.big[c as usize].0;
            if f > base + est(c) {
                continue;
            }
            n += 1;
            if c == g || n > 60_000 {
                break;
            }
            let (x, z) = (c % WN, c / WN);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (a, b) = (x + dx, z + dz);
                if a < 0 || b < 0 || a >= WN || b >= WN {
                    continue;
                }
                let k = b * WN + a;
                let v = self.g.wide[k as usize] as u32;
                if v == 0 {
                    continue;
                }
                let v = base + if dx != 0 && dz != 0 { v * 14 / 10 } else { v };
                let o = &mut self.big[k as usize];
                if o.2 != st || v < o.0 {
                    *o = (v, c, st);
                    open.push((Reverse(v + est(k)), k));
                }
            }
        }
        let mut out = vec![to];
        let mut c = g;
        while self.big[c as usize].2 == st && self.big[c as usize].1 != -1 {
            out.push(wpos(c, w));
            c = self.big[c as usize].1;
        }
        out
    }

    /// Pinong ruta sa loob ng ~40 m. Ibinabalik ang pinakamalapit na maaabot kapag sarado ang dulo.
    fn local_(&mut self, w: &World, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let id = |p: Vec3| ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
        let (s, g) = (id(from), id(to));
        // index sa loob ng parisukat na nakasentro sa pinagsimulan
        let ix = |c: (i32, i32)| ((c.1 - s.1 + WIN) * WW + c.0 - s.0 + WIN) as usize;
        let at = |i: i32| (i % WW + s.0 - WIN, i / WW + s.1 - WIN);
        let est = |c: (i32, i32)| {
            let (dx, dz) = ((c.0 - g.0).unsigned_abs(), (c.1 - g.1).unsigned_abs());
            13 * dx.max(dz) + 5 * dx.min(dz)
        };
        self.stamp += 1;
        let st = self.stamp;
        self.small[ix(s)] = (0, -1, (from.y * 50.0) as i16, st);
        let mut open = BinaryHeap::from([(Reverse(est(s)), ix(s) as i32)]);
        let (mut best, mut best_e, mut n) = (s, est(s), 0);
        while let Some((Reverse(f), i)) = open.pop() {
            let c = at(i);
            let (base, _, y, _) = self.small[i as usize];
            let e = est(c);
            if f > base + e {
                continue;
            }
            n += 1;
            if e < best_e {
                (best, best_e) = (c, e);
            }
            if c == g || n > 4000 {
                break;
            }
            let ok = |me: &mut Nav, d: (i32, i32)| -> Option<i16> {
                let k = (c.0 + d.0, c.1 + d.1);
                if (k.0 - s.0).abs() > WIN || (k.1 - s.1).abs() > WIN {
                    return None;
                }
                let v = me.cell(w, k.0, k.1).0;
                if v == BLOCK || (v - y) >= 34 || (v - y) <= -90 {
                    return None;
                }
                if v - y >= 23 {
                    // hagdan: tingnan ang baitang sa pagitan
                    let m = Vec3::new((c.0 + k.0 + 1) as f32 * 0.5 * CELL, 0.0, (c.1 + k.1 + 1) as f32 * 0.5 * CELL);
                    let h = (w.floor(m, RADIUS, v as f32 / 50.0 + 0.02) * 50.0) as i16;
                    if h - y >= 23 || v - h >= 23 {
                        return None;
                    }
                }
                // kapag may usog, baka may manipis na pader sa pagitan
                let (a, b) = (me.cell(w, c.0, c.1).1 as usize % 9, me.cell(w, k.0, k.1).1 as usize);
                if a + b > 0 {
                    let q = |c: (i32, i32), s: usize| Vec3::new((c.0 as f32 + 0.5) * CELL + SHIFT[s].0, y.max(v) as f32 / 50.0, (c.1 as f32 + 0.5) * CELL + SHIFT[s].1);
                    let (p, q) = (q(c, a), q(k, b));
                    let r = Vec3::new(RADIUS, 0.0, RADIUS);
                    if w.overlaps(p.min(q) - r + Vec3::Y * 0.47, p.max(q) + r + Vec3::Y * STAND_H) {
                        return None;
                    }
                }
                Some(v)
            };
            let side = [(1, 0), (0, 1), (-1, 0), (0, -1)].map(|d| (d, ok(self, d)));
            for q in 0..8 {
                let (d, v) = if q < 4 {
                    side[q]
                } else {
                    let (a, b) = (side[q - 4], side[(q - 3) % 4]);
                    if a.1.is_none() || b.1.is_none() {
                        continue;
                    }
                    let d = (a.0.0 + b.0.0, a.0.1 + b.0.1);
                    (d, ok(self, d))
                };
                let Some(v) = v else { continue };
                let k = (c.0 + d.0, c.1 + d.1);
                let cost = base + if q > 3 { 14 } else { 10 };
                let o = &mut self.small[ix(k)];
                if o.3 != st || cost < o.0 {
                    *o = (cost, i, v, st);
                    open.push((Reverse(cost + est(k)), ix(k) as i32));
                }
            }
        }
        let mut out = vec![];
        let mut c = best;
        while c != s {
            let (_, p, y, _) = self.small[ix(c)];
            let (dx, dz) = SHIFT[self.cell(w, c.0, c.1).1 as usize];
            out.push(Vec3::new((c.0 as f32 + 0.5) * CELL + dx, y as f32 / 50.0, (c.1 as f32 + 0.5) * CELL + dz));
            c = at(p);
        }
        out
    }
}
