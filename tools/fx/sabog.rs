// Simulation ng pagsabog: likidong 3D (MAC grid) na may gatong, init at uling, tapos iginuguhit bilang 64 na larawan.
// rustc -O -C target-cpu=native tools/fx/sabog.rs -o /tmp/sb/sabog && /tmp/sb/sabog N BINHI /tmp/sb/frames.raw ; tapos python3 tools/fx/sabog.py
// Labas: 64 x 256 x 256 x 4 na f32: liwanag ng araw, liwanag ng langit, init, kapal (premultiplied ang unang tatlo).
use std::{env, fs::File, io::Write, thread};
const TH: usize = 2;
const LAWAK: f32 = 10.0; // metro ang bawat gilid ng kahon
const FR: usize = 64;
const PX: usize = 256;
const HABA: f32 = 2.7; // segundo
type F = Vec<f32>;
#[derive(Clone, Copy)]
struct G { n: usize }
impl G {
    #[inline] fn at(&self, i: usize, j: usize, k: usize) -> usize { i + self.n * (j + self.n * k) }
    #[inline] fn get(&self, f: &[f32], x: f32, y: f32, z: f32) -> f32 {
        let m = self.n as f32 - 1.001;
        let (x, y, z) = (x.clamp(0.0, m), y.clamp(0.0, m), z.clamp(0.0, m));
        let (i, j, k) = (x as usize, y as usize, z as usize);
        let (a, b, c) = (x - i as f32, y - j as f32, z - k as f32);
        let o = self.at(i, j, k);
        let (dy, dz) = (self.n, self.n * self.n);
        let l = |o: usize| f[o] + (f[o + 1] - f[o]) * a;
        let (p, q) = (l(o) + (l(o + dy) - l(o)) * b, l(o + dz) + (l(o + dz + dy) - l(o + dz)) * b);
        p + (q - p) * c
    }
    #[inline] fn lim(&self, f: &[f32], x: f32, y: f32, z: f32) -> (f32, f32) {
        let m = self.n as f32 - 1.001;
        let o = self.at(x.clamp(0.0, m) as usize, y.clamp(0.0, m) as usize, z.clamp(0.0, m) as usize);
        let (mut a, mut b) = (f32::MAX, f32::MIN);
        for d in [0, 1, self.n, self.n + 1] { for e in [0, self.n * self.n] { let v = f[o + d + e]; a = a.min(v); b = b.max(v); } }
        (a, b)
    }
    /// Punan ang bawat selda nang sabay-sabay.
    fn fill(&self, out: &mut F, f: impl Fn(usize, usize, usize) -> f32 + Sync) {
        let n = self.n;
        let part = n.div_ceil(TH) * n * n;
        thread::scope(|s| for (t, c) in out.chunks_mut(part).enumerate() {
            let f = &f;
            s.spawn(move || for (q, v) in c.iter_mut().enumerate() { let o = q + t * part; *v = f(o % n, o / n % n, o / n / n); });
        });
    }
}
struct Vel { u: F, v: F, w: F }
impl Vel {
    #[inline] fn at(&self, g: &G, x: f32, y: f32, z: f32) -> [f32; 3] { [g.get(&self.u, x, y - 0.5, z - 0.5), g.get(&self.v, x - 0.5, y, z - 0.5), g.get(&self.w, x - 0.5, y - 0.5, z)] }
}
/// MacCormack: dalhin ang f ng daloy nang hindi gaanong lumalabo.
fn advect(g: &G, f: &F, vel: &Vel, dt: f32, off: [f32; 3]) -> F {
    let back = |i: usize, j: usize, k: usize, s: f32| {
        let p = [i as f32 + off[0], j as f32 + off[1], k as f32 + off[2]];
        let a = vel.at(g, p[0], p[1], p[2]);
        let b = vel.at(g, p[0] - 0.5 * s * a[0], p[1] - 0.5 * s * a[1], p[2] - 0.5 * s * a[2]);
        [p[0] - s * b[0] - off[0], p[1] - s * b[1] - off[1], p[2] - s * b[2] - off[2]]
    };
    let mut a = vec![0.0; f.len()];
    g.fill(&mut a, |i, j, k| { let q = back(i, j, k, dt); g.get(f, q[0], q[1], q[2]) });
    let mut b = vec![0.0; f.len()];
    g.fill(&mut b, |i, j, k| {
        let q = back(i, j, k, -dt);
        let e = g.get(&a, q[0], q[1], q[2]);
        let o = g.at(i, j, k);
        let q = back(i, j, k, dt);
        let (lo, hi) = g.lim(f, q[0], q[1], q[2]);
        (a[o] + 0.5 * (f[o] - e)).clamp(lo, hi)
    });
    b
}
fn hash(i: i32, j: i32, k: i32, s: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(374761393) ^ (j as u32).wrapping_mul(668265263) ^ (k as u32).wrapping_mul(2147483647) ^ s.wrapping_mul(1274126177);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177); h ^= h >> 16; h = h.wrapping_mul(2246822519); h ^= h >> 13;
    h as f32 / u32::MAX as f32
}
fn noise(x: f32, y: f32, z: f32, s: u32) -> f32 {
    let (i, j, k) = (x.floor(), y.floor(), z.floor());
    let q = |v: f32| v * v * (3.0 - 2.0 * v);
    let (a, b, c) = (q(x - i), q(y - j), q(z - k));
    let (i, j, k) = (i as i32, j as i32, k as i32);
    let l = |j: i32, k: i32| hash(i, j, k, s) * (1.0 - a) + hash(i + 1, j, k, s) * a;
    ((l(j, k) * (1.0 - b) + l(j + 1, k) * b) * (1.0 - c) + (l(j, k + 1) * (1.0 - b) + l(j + 1, k + 1) * b) * c) * 2.0 - 1.0
}
fn fbm(x: f32, y: f32, z: f32, s: u32, n: usize) -> f32 { let (mut a, mut f, mut t) = (0.5, 1.0, 0.0); for o in 0..n { t += a * noise(x * f, y * f, z * f, s + o as u32); a *= 0.55; f *= 2.03; } t }

fn main() {
    let a: Vec<String> = env::args().collect();
    let n: usize = a[1].parse().unwrap(); let seed: u32 = a[2].parse().unwrap(); let mut out = File::create(&a[3]).unwrap();
    let g = G { n }; let len = n * n * n; let h = LAWAK / n as f32;
    let z0 = || vec![0.0f32; len];
    let mut vel = Vel { u: z0(), v: z0(), w: z0() };
    let (mut fuel, mut temp, mut soot, mut p) = (z0(), z0(), z0(), z0());
    let mid = LAWAK * 0.5;
    // panimulang bola: hindi pantay ang gilid, may mga buga sa iba't ibang direksyon
    let shape = |x: f32, y: f32, z: f32| { let d = (x * x + y * y + z * z).sqrt().max(1e-3); let (a, b, c) = (x / d, y / d, z / d); (d, 1.0 + 0.34 * fbm(a * 1.9, b * 1.9, c * 1.9, seed, 3) + 0.42 * fbm(a * 5.0, b * 5.0, c * 5.0, seed + 9, 3)) };
    let r0 = 0.95;
    let ball = |i: usize, j: usize, k: usize| { let (x, y, z) = ((i as f32 + 0.5) * h - mid, (j as f32 + 0.5) * h - 0.35, (k as f32 + 0.5) * h - mid); let (d, s) = shape(x, y, z); ((r0 * s - d) / 0.22).clamp(0.0, 1.0) };
    g.fill(&mut fuel, |i, j, k| ball(i, j, k) * (0.75 + 0.5 * fbm(i as f32 * h * 3.0, j as f32 * h * 3.0, k as f32 * h * 3.0, seed + 20, 3)));
    g.fill(&mut temp, |i, j, k| ball(i, j, k));
    let push = |x: f32, y: f32, z: f32, ax: usize| { let (d, s) = shape(x, y, z); let v = 15.0 * s * s * (-(d / (r0 * 1.3 * s)).powi(4)).exp() * (d / r0).min(1.0); let e = [x, y.max(-0.1) * 1.05 + 0.10, z][ax] / d; v * e / h };
    g.fill(&mut vel.u, |i, j, k| push(i as f32 * h - mid, (j as f32 + 0.5) * h - 0.35, (k as f32 + 0.5) * h - mid, 0));
    g.fill(&mut vel.v, |i, j, k| push((i as f32 + 0.5) * h - mid, j as f32 * h - 0.35, (k as f32 + 0.5) * h - mid, 1));
    g.fill(&mut vel.w, |i, j, k| push((i as f32 + 0.5) * h - mid, (j as f32 + 0.5) * h - 0.35, k as f32 * h - mid, 2));
    let mut t = 0.0f32;
    for fr in 0..FR {
        let goal = 0.012 + HABA * (fr as f32 / (FR - 1) as f32).powf(1.65);
        while t < goal - 1e-5 {
            let vmax = vel.u.iter().chain(&vel.v).chain(&vel.w).fold(1.0f32, |a, b| a.max(b.abs()));
            let dt = (goal - t).min(3.2 / vmax).min(0.030);
            t += dt;
            // dala ng daloy
            let c = [0.5, 0.5, 0.5];
            let (f2, t2, s2) = (advect(&g, &fuel, &vel, dt, c), advect(&g, &temp, &vel, dt, c), advect(&g, &soot, &vel, dt, c));
            let (u2, v2, w2) = (advect(&g, &vel.u, &vel, dt, [0.0, 0.5, 0.5]), advect(&g, &vel.v, &vel, dt, [0.5, 0.0, 0.5]), advect(&g, &vel.w, &vel, dt, [0.5, 0.5, 0.0]));
            (fuel, temp, soot) = (f2, t2, s2);
            (vel.u, vel.v, vel.w) = (u2, v2, w2);
            // sunog: nauubos ang gatong, umiinit at lumalawak ang hangin, naiiwan ang uling
            let mut grow = z0();
            for o in 0..len {
                let burn = fuel[o] * (1.0 - (-3.6 * dt).exp()) * (temp[o] > 0.12) as i32 as f32;
                fuel[o] -= burn;
                temp[o] = (temp[o] + burn * 1.25).min(1.6);
                soot[o] += burn * 1.35;
                grow[o] = burn / dt * 2.6;
                let q = temp[o];
                temp[o] = (q - dt * (0.95 * q * q * q + 0.42 * q)).max(0.0);
                soot[o] *= 1.0 - 0.16 * dt;
            }
            // ikot (vorticity confinement)
            let mut om = [z0(), z0(), z0()];
            { let (u, v, w) = (&vel.u, &vel.v, &vel.w); let ok = |i: usize, j: usize, k: usize| i > 0 && j > 0 && k > 0 && i < n - 1 && j < n - 1 && k < n - 1; let (dy, dz) = (n, n * n);
              g.fill(&mut om[0], |i, j, k| if ok(i, j, k) { let o = g.at(i, j, k); 0.5 * (w[o + dy] - w[o - dy] - v[o + dz] + v[o - dz]) } else { 0.0 });
              g.fill(&mut om[1], |i, j, k| if ok(i, j, k) { let o = g.at(i, j, k); 0.5 * (u[o + dz] - u[o - dz] - w[o + 1] + w[o - 1]) } else { 0.0 });
              g.fill(&mut om[2], |i, j, k| if ok(i, j, k) { let o = g.at(i, j, k); 0.5 * (v[o + 1] - v[o - 1] - u[o + dy] + u[o - dy]) } else { 0.0 }); }
            let mut mag = z0();
            g.fill(&mut mag, |i, j, k| { let o = g.at(i, j, k); (om[0][o].powi(2) + om[1][o].powi(2) + om[2][o].powi(2)).sqrt() });
            let eps = 0.34;
            let conf = |i: usize, j: usize, k: usize, ax: usize| {
                if i < 2 || j < 2 || k < 2 || i > n - 3 || j > n - 3 || k > n - 3 { return 0.0; }
                let o = g.at(i, j, k); let (dy, dz) = (n, n * n);
                let q = [mag[o + 1] - mag[o - 1], mag[o + dy] - mag[o - dy], mag[o + dz] - mag[o - dz]]; let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() + 1e-4;
                let (b, c) = ((ax + 1) % 3, (ax + 2) % 3);
                eps * (q[b] / l * om[c][o] - q[c] / l * om[b][o])
            };
            let lift = |o: usize| (9.5 * temp[o] - 0.55 * soot[o].min(2.0)) / h;
            let mut add = z0();
            g.fill(&mut add, |i, j, k| vel.u[g.at(i, j, k)] * (1.0 - 0.25 * dt) + dt * conf(i, j, k, 0)); std::mem::swap(&mut vel.u, &mut add);
            g.fill(&mut add, |i, j, k| { let o = g.at(i, j, k); vel.v[o] * (1.0 - 0.25 * dt) + dt * (conf(i, j, k, 1) + if j > 0 { 0.5 * (lift(o) + lift(o - n)) } else { 0.0 }) }); std::mem::swap(&mut vel.v, &mut add);
            g.fill(&mut add, |i, j, k| vel.w[g.at(i, j, k)] * (1.0 - 0.25 * dt) + dt * conf(i, j, k, 2)); std::mem::swap(&mut vel.w, &mut add);
            for k in 0..n { for i in 0..n { vel.v[g.at(i, 0, k)] = 0.0; } }
            // presyon: ang lupa ay pader, bukas ang ibang gilid
            let mut div = z0();
            g.fill(&mut div, |i, j, k| { let o = g.at(i, j, k); let r = |f: &F, d: usize, ok: bool| if ok { f[o + d] } else { f[o] }; r(&vel.u, 1, i < n - 1) - vel.u[o] + r(&vel.v, n, j < n - 1) - vel.v[o] + r(&vel.w, n * n, k < n - 1) - vel.w[o] - grow[o] });
            for it in 0..44 {
                for c in 0..2 {
                    let ptr = p.as_mut_ptr() as usize; let div = &div;
                    thread::scope(|s| for th in 0..TH { s.spawn(move || { let p = ptr as *mut f32;
                        for k in (n * th / TH)..(n * (th + 1) / TH) { for j in 0..n { let mut i = (j + k + c) % 2; while i < n { unsafe {
                            let o = i + n * (j + n * k); let v = |ok: bool, d: isize| if ok { *p.offset(o as isize + d) } else { 0.0 };
                            let mut q = 6.0; let mut s_ = v(i > 0, -1) + v(i < n - 1, 1) + v(j < n - 1, n as isize) + v(k > 0, -((n * n) as isize)) + v(k < n - 1, (n * n) as isize);
                            if j > 0 { s_ += *p.offset(o as isize - n as isize) } else { q = 5.0 }
                            let new = (s_ - div[o]) / q; let w = if it < 40 { 1.72 } else { 1.0 }; *p.add(o) += w * (new - *p.add(o));
                        } i += 2; } } }
                    }); });
                }
            }
            g.fill(&mut add, |i, j, k| { let o = g.at(i, j, k); vel.u[o] - p[o] + if i > 0 { p[o - 1] } else { 0.0 } }); std::mem::swap(&mut vel.u, &mut add);
            g.fill(&mut add, |i, j, k| { let o = g.at(i, j, k); if j > 0 { vel.v[o] - p[o] + p[o - n] } else { 0.0 } }); std::mem::swap(&mut vel.v, &mut add);
            g.fill(&mut add, |i, j, k| { let o = g.at(i, j, k); vel.w[o] - p[o] + if k > 0 { p[o - n * n] } else { 0.0 } }); std::mem::swap(&mut vel.w, &mut add);
        }
        // ---- iguhit: kapal bawat metro, anino mula sa araw, langit, at liwanag ng sariling apoy
        let sig = |s: f32, q: f32| 5.5 * (s - 0.02).max(0.0) + 0.8 * (q - 0.12).max(0.0);
        let mut ext = z0(); g.fill(&mut ext, |i, j, k| { let o = g.at(i, j, k); sig(soot[o], temp[o]) });
        let m = n / 2; let gm = G { n: m }; let lit = |dir: [f32; 3], len: usize| { let mut l = vec![0.0f32; m * m * m]; gm.fill(&mut l, |i, j, k| { let mut q = [i as f32 * 2.0 + 0.5, j as f32 * 2.0 + 0.5, k as f32 * 2.0 + 0.5]; let mut s = 0.0; for _ in 0..len { for a in 0..3 { q[a] += dir[a] * 2.0; } if q.iter().any(|v| *v < 0.0 || *v > n as f32 - 1.0) { break; } s += g.get(&ext, q[0], q[1], q[2]); } (-s * 2.0 * h).exp() }); l };
        let nr = |v: [f32; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); [v[0] / l, v[1] / l, v[2] / l] };
        let sun = lit(nr([0.60, 0.70, 0.45]), n / 3);
        let sky: Vec<F> = [[0.0, 1.0, 0.0], [0.75, 0.6, 0.2], [-0.75, 0.6, 0.2], [0.0, 0.5, 0.85]].iter().map(|d| lit(nr(*d), n / 8)).collect();
        // ningning ng apoy na kumakalat sa usok sa paligid
        let mut heat = vec![0.0f32; m * m * m]; gm.fill(&mut heat, |i, j, k| { let q = g.get(&temp, i as f32 * 2.0 + 0.5, j as f32 * 2.0 + 0.5, k as f32 * 2.0 + 0.5); (q - 0.22).max(0.0).powi(2) * 6.0 });
        for _ in 0..3 { for d in [1usize, m, m * m] { let r = (m / 22).max(1); let src = heat.clone(); let mm = m * m * m; gm.fill(&mut heat, |i, j, k| { let o = gm.at(i, j, k); let mut s = 0.0; for q in 0..=2 * r { let x = o as isize + (q as isize - r as isize) * d as isize; if x >= 0 && (x as usize) < mm { s += src[x as usize]; } } s / (2 * r + 1) as f32 }); } }
        let part = PX.div_ceil(TH) * PX;
        let mut img = vec![[0.0f32; 4]; PX * PX];
        thread::scope(|s| for (th, c) in img.chunks_mut(part).enumerate() { let (g, ext, temp, sun, sky, heat, soot) = (&g, &ext, &temp, &sun, &sky, &heat, &soot); let gm = &gm; let tt = t; s.spawn(move || for (q, o) in c.iter_mut().enumerate() {
            let q = q + th * part; let (px, py) = ((q % PX) as f32 + 0.5, (q / PX) as f32 + 0.5); let (x, y) = (px / PX as f32 * n as f32 - 0.5, (1.0 - py / PX as f32) * n as f32 - 0.5);
            let mut tr = 1.0f32; let mut z = n as f32 - 1.0; let st = 0.6f32;
            while z > 0.0 && tr > 0.004 {
                // pinong gulo na mas pino kaysa sa grid; umaakyat kasabay ng usok
                let (wx, wy, wz) = (x * h, y * h - tt * 1.1, z * h);
                let e0 = g.get(ext, x, y, z);
                if e0 > 0.004 {
                    let d1 = fbm(wx * 3.1, wy * 3.1, wz * 3.1, 77, 3) * 1.5; let d2 = fbm(wx * 3.1 + 9.0, wy * 3.1, wz * 3.1 + 4.0, 99, 3) * 1.5;
                    let (qx, qy) = (x + d1, y + d2);
                    let edge = 1.0 + 1.1 * fbm(wx * 5.5, wy * 5.5, wz * 5.5, 31, 3);
                    let e = (g.get(ext, qx, qy, z) * edge.max(0.15)).max(0.0); let _ = soot;
                    let (hx, hy, hz) = ((qx - 0.5) * 0.5, (qy - 0.5) * 0.5, (z - 0.5) * 0.5);
                    let al = 1.0 - (-e * st * h).exp(); let w = tr * al;
                    let q = g.get(temp, qx, qy, z); let fire = (q - 0.20).max(0.0).powi(2) * 7.0 * (0.8 + 0.6 * edge.min(1.4));
                    o[0] += w * gm.get(sun, hx, hy, hz); o[1] += w * sky.iter().map(|s| gm.get(s, hx, hy, hz)).sum::<f32>() * 0.25; o[2] += w * (fire + 0.32 * gm.get(heat, hx, hy, hz)); tr *= 1.0 - al;
                }
                z -= st;
            }
            o[3] = 1.0 - tr;
        }); });
        let bytes: Vec<u8> = img.iter().flatten().flat_map(|v| v.to_le_bytes()).collect(); out.write_all(&bytes).unwrap();
        if fr % 4 == 0 { eprintln!("frame {fr} t {t:.2} init {:.2} uling {:.0}", temp.iter().fold(0.0f32, |a, b| a.max(*b)), soot.iter().sum::<f32>() * h * h * h); }
    }
}
