//! Ragdoll: malambot na bagsak ng katawan. Labinlimang punto na pinagdurugtong ng mga buto (verlet), bumabangga sa lupa,
//! pader at sasakyan, at itinutulak ng bala, sabog at bangga. Sa bawat PC lang ito; hindi dumadaan sa server.
use crate::rig::{ARM, ARMT, FORE, FORET, HAND, Joints, N, SIDE, THIGH, THIGHT, SHIN};
use crate::session::{GameMsg, Session};
use bevy::prelude::*;
use shared::net::{Cause, ServerMsg};
use shared::{Car, WeaponId, World};
use std::collections::HashMap;

const P: usize = 15;
const PEL: usize = 0;
const CHE: usize = 1;
const HEA: usize = 2;
const SHR: [usize; 2] = [3, 4];
const ELB: [usize; 2] = [5, 6];
const KAM: [usize; 2] = [7, 8];
const HIT: [usize; 2] = [9, 10];
const TUH: [usize; 2] = [11, 12];
const PAA: [usize; 2] = [13, 14];
const R: [f32; P] = [0.115, 0.13, 0.105, 0.07, 0.07, 0.045, 0.045, 0.04, 0.04, 0.09, 0.09, 0.06, 0.06, 0.055, 0.055];
const H: f32 = 1.0 / 90.0;

/// Ano ang tumulak sa katawan noong namatay.
#[derive(Clone, Copy, Debug)]
pub struct Tulak {
    pub dir: Vec3,
    pub speed: f32,
    pub head: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Sabog {
    pub at: Vec3,
    pub size: f32,
    pub age: f32,
}
#[derive(Resource, Default)]
pub struct Falls {
    pub hits: HashMap<u8, (Tulak, f32)>,
    pub blasts: Vec<Sabog>,
}
pub fn listen(mut f: ResMut<Falls>, mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, time: Res<Time>) {
    let dt = time.delta_secs();
    f.hits.retain(|_, h| { h.1 += dt; h.1 < 2.0 });
    for b in &mut f.blasts {
        b.age += dt;
    }
    f.blasts.retain(|b| b.age < 0.6);
    let Some(s) = session else {
        msgs.clear();
        return;
    };
    for m in msgs.read() {
        match m {
            GameMsg::Net(ServerMsg::Boom { pos, size }) => f.blasts.push(Sabog { at: *pos, size: *size, age: 0.0 }),
            GameMsg::Net(ServerMsg::Kill { killer, victim, cause, head, at }) => {
                let from = killer.and_then(|k| if Some(k) == s.id { s.me.map(|m| m.pos) } else { s.remotes.get(&k).and_then(|r| r.now).map(|v| v.pos) });
                let away = from.map_or(Vec3::ZERO, |p| (*at - p).with_y(0.0).normalize_or_zero());
                let (dir, speed) = match cause {
                    // ang sabog ay hawak ng `blasts`
                    Cause::Gun(w) if w.stats().blast.is_some() || *w == WeaponId::Frag || *w == WeaponId::Molotov => (Vec3::ZERO, 0.0),
                    Cause::Gun(w) => (away + Vec3::Y * 0.12, match w { WeaponId::Vk12 => 6.5, WeaponId::Lr7 | WeaponId::K30 => 5.5, _ if w.melee() => 2.4, _ if w.class() == 2 => 2.2, _ => 3.2 }),
                    Cause::Car(_) => {
                        let v = s.cars.values().min_by(|a, b| a.now.pos.distance(*at).total_cmp(&b.now.pos.distance(*at))).map_or(Vec3::ZERO, |c| c.now.vel());
                        (v.normalize_or(away) + Vec3::Y * 0.42, (v.length() * 0.85).clamp(4.0, 17.0))
                    }
                    _ => (Vec3::ZERO, 0.0),
                };
                f.hits.insert(*victim, (Tulak { dir, speed, head: *head }, 0.0));
            }
            _ => {}
        }
    }
}

fn frame(right: Vec3, up: Vec3) -> Quat {
    let x = right.normalize_or(Vec3::X);
    let y = (up - x * up.dot(x)).normalize_or(Vec3::Y);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}
fn arc(a: Vec3, b: Vec3) -> Quat {
    Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y))
}

#[derive(Clone)]
pub struct Rag {
    p: [Vec3; P],
    q: [Vec3; P],
    /// Mga pwesto at buto noong nagsimula, sa mundo.
    p0: [Vec3; P],
    j0: Joints,
    links: Vec<(usize, usize, f32, f32)>,
    apart: Vec<(usize, usize, f32)>,
    fwd0: Vec3,
    gun: [Vec3; 2],
    gun_q: [Vec3; 2],
    gun0: Transform,
    pub age: f32,
    acc: f32,
    calm: f32,
}
impl Rag {
    /// `joints` at `gun` ay nasa mundo na.
    pub fn new(joints: Joints, gun: Transform, vel: Vec3, facing: Vec3) -> Rag {
        let j = |b: usize| joints[b].0;
        let mut p = [Vec3::ZERO; P];
        p[PEL] = j(0);
        p[CHE] = j(2);
        p[HEA] = j(4) + (j(4) - j(3)).normalize_or(Vec3::Y) * 0.10;
        for k in 0..2 {
            let s = SIDE[k];
            (p[SHR[k]], p[ELB[k]], p[KAM[k]]) = (j(s + ARM), j(s + FORE), j(s + HAND));
            (p[HIT[k]], p[TUH[k]], p[PAA[k]]) = (j(s + THIGH), j(s + SHIN), j(s + SHIN + 1));
        }
        let l = |a: usize, b: usize, k: f32| (a, b, p[a].distance(p[b]), k);
        let mut links = vec![l(PEL, CHE, 1.0), l(HIT[0], HIT[1], 1.0), l(SHR[0], SHR[1], 1.0), l(CHE, HEA, 1.0)];
        let mut apart = vec![(TUH[0], TUH[1], 0.13), (PAA[0], PAA[1], 0.11), (HEA, PEL, p[HEA].distance(p[PEL]) * 0.80), (KAM[0], KAM[1], 0.08)];
        for k in 0..2 {
            links.extend([l(PEL, HIT[k], 1.0), l(CHE, SHR[k], 1.0), l(PEL, SHR[k], 0.7), l(CHE, HIT[k], 0.7), l(HEA, SHR[k], 0.35), l(SHR[k], HIT[1 - k], 0.35), l(SHR[k], ELB[k], 1.0), l(ELB[k], KAM[k], 1.0), l(HIT[k], TUH[k], 1.0), l(TUH[k], PAA[k], 1.0)]);
            let (arm, leg) = (p[SHR[k]].distance(p[ELB[k]]) + p[ELB[k]].distance(p[KAM[k]]), p[HIT[k]].distance(p[TUH[k]]) + p[TUH[k]].distance(p[PAA[k]]));
            apart.extend([(SHR[k], KAM[k], arm * 0.32), (HIT[k], PAA[k], leg * 0.42), (TUH[k], CHE, 0.34), (KAM[k], PEL, 0.17), (ELB[k], PEL, 0.15), (KAM[k], HEA, 0.15)]);
        }
        let q = p.map(|x| x - vel * H);
        let d = gun.rotation * Vec3::NEG_Z;
        let g = [gun.translation - d * 0.22, gun.translation + d * 0.30];
        Rag { p, q, p0: p, j0: joints, links, apart, fwd0: facing, gun: g, gun_q: [g[0] - (vel * 0.8 + Vec3::new(0.4, 1.0, 0.2)) * H, g[1] - (vel * 0.8 + Vec3::new(-0.2, 1.7, 0.5)) * H], gun0: gun, age: 0.0, acc: 0.0, calm: 0.0 }
    }
    fn add(&mut self, k: usize, v: Vec3) {
        self.q[k] -= v * H;
        self.calm = 0.0;
    }
    pub fn hit(&mut self, t: Tulak) {
        for k in 0..P {
            // sa ulo o dibdib tumama, humahabol ang ibaba
            let w = match (t.head, k) { (true, HEA) => 1.5, (true, CHE | 3 | 4) => 0.7, (true, _) => 0.25, (_, HEA | CHE | 3 | 4) => 1.15, (_, PEL | 9 | 10) => 0.75, _ => 0.45 };
            self.add(k, t.dir * t.speed * w);
        }
    }
    pub fn blast(&mut self, b: &Sabog) {
        let mid = self.p[PEL];
        let reach = 7.5 * b.size;
        if mid.distance(b.at) > reach {
            return;
        }
        for k in 0..P {
            let d = self.p[k] - b.at;
            let near = (1.0 - d.length() / reach).clamp(0.0, 1.0);
            // mas malakas sa mga bahaging malapit: kaya umiikot ang katawan sa ere
            let v = (d.normalize_or(Vec3::Y) * 6.6 + Vec3::Y * 4.4) * near.powf(0.75) * b.size.sqrt();
            self.add(k, v * if k >= 5 { 1.12 } else { 1.0 });
        }
        for g in &mut self.gun_q {
            *g -= (mid - b.at + Vec3::Y).normalize_or(Vec3::Y) * 6.0 * H;
        }
    }
    pub fn asleep(&self) -> bool {
        self.calm > 0.7 || self.age > 9.0
    }
    pub fn step(&mut self, dt: f32, w: &World, cars: &[Car]) {
        self.age += dt;
        if self.asleep() {
            return;
        }
        self.acc = (self.acc + dt).min(0.12);
        while self.acc >= H {
            self.acc -= H;
            self.tick(w, cars);
        }
    }
    fn tick(&mut self, w: &World, cars: &[Car]) {
        let mut top = 0.0f32;
        for k in 0..P {
            let v = (self.p[k] - self.q[k]).clamp_length_max(26.0 * H);
            top = top.max(v.length() / H);
            // sa tubig: lumulutang at bumabagal
            let wet = self.p[k].y < 0.0;
            self.q[k] = self.p[k];
            self.p[k] += v * if wet { 0.955 } else { 0.997 } - Vec3::Y * if wet { -0.8 * (-self.p[k].y).min(1.0) } else { 11.5 } * H * H;
        }
        for g in 0..2 {
            let v = (self.gun[g] - self.gun_q[g]).clamp_length_max(22.0 * H);
            self.gun_q[g] = self.gun[g];
            self.gun[g] += v * 0.996 - Vec3::Y * 11.5 * H * H;
        }
        // harap ng katawan ngayon, para sa tamang tiklop ng tuhod at siko
        let turn = frame(self.p[HIT[0]] - self.p[HIT[1]], self.p[CHE] - self.p[PEL]) * frame(self.p0[HIT[0]] - self.p0[HIT[1]], self.p0[CHE] - self.p0[PEL]).inverse();
        let fwd = turn * self.fwd0;
        for _ in 0..7 {
            for (a, b, l, k) in self.links.iter().copied() {
                let d = self.p[b] - self.p[a];
                let n = d.length().max(1e-4);
                let m = d * (0.5 * k * (n - l) / n);
                self.p[a] += m;
                self.p[b] -= m;
            }
            for (a, b, l) in self.apart.iter().copied() {
                let d = self.p[b] - self.p[a];
                let n = d.length();
                if n < l {
                    let m = d.normalize_or(Vec3::X) * (0.4 * (n - l));
                    self.p[a] += m;
                    self.p[b] -= m;
                }
            }
            for k in 0..2 {
                for (a, m, b, way) in [(HIT[k], TUH[k], PAA[k], 1.0f32), (SHR[k], ELB[k], KAM[k], -1.0)] {
                    let bend = (self.p[m] - (self.p[a] + self.p[b]) * 0.5).dot(fwd) * way;
                    if bend < 0.012 {
                        let f = fwd * way * (0.012 - bend) * 0.22;
                        self.p[m] += f;
                        self.p[a] -= f * 0.5;
                        self.p[b] -= f * 0.5;
                    }
                }
            }
            for k in 0..P {
                solid(&mut self.p[k], &mut self.q[k], R[k], w, cars);
            }
        }
        let l = self.gun0.rotation * Vec3::NEG_Z * 0.52;
        for _ in 0..3 {
            let d = self.gun[1] - self.gun[0];
            let m = d * (0.5 * (d.length() - l.length()) / d.length().max(1e-4));
            self.gun[0] += m;
            self.gun[1] -= m;
            for g in 0..2 {
                solid(&mut self.gun[g], &mut self.gun_q[g], 0.035, w, &[]);
            }
        }
        self.calm = if top < 0.28 { self.calm + H } else { 0.0 };
    }
    /// Pwesto ng ugat ng tauhan para sa kasalukuyang bagsak.
    pub fn root(&self) -> Vec3 {
        self.p[PEL] - Vec3::Y * 0.55
    }
    pub fn head(&self) -> Vec3 {
        self.p[HEA]
    }
    /// Mga buto at baril kaugnay ng `root`, walang ikot ang ugat.
    pub fn pose(&self) -> (Joints, Transform) {
        let (p, o) = (&self.p, &self.p0);
        let hips = frame(p[HIT[0]] - p[HIT[1]], p[CHE] - p[PEL]) * frame(o[HIT[0]] - o[HIT[1]], o[CHE] - o[PEL]).inverse();
        let sho = |p: &[Vec3; P]| (p[SHR[0]] + p[SHR[1]]) * 0.5;
        let chest = frame(p[SHR[0]] - p[SHR[1]], sho(p) - p[PEL]) * frame(o[SHR[0]] - o[SHR[1]], sho(o) - o[PEL]).inverse();
        let head = arc(chest * (o[HEA] - o[CHE]), p[HEA] - p[CHE]) * chest;
        let limb = |up: Quat, a: usize, b: usize| arc(up * (o[b] - o[a]), p[b] - p[a]) * up;
        let base = self.root();
        let mut out = self.j0;
        let mut set = |b: usize, a: usize, d: Quat, q: Quat| out[b] = (p[a] + d * (self.j0[b].0 - o[a]) - base, q * self.j0[b].1);
        set(0, PEL, hips, hips);
        set(1, PEL, hips, hips.slerp(chest, 0.5));
        set(2, CHE, chest, chest);
        set(3, CHE, chest, chest.slerp(head, 0.5));
        set(4, CHE, chest.slerp(head, 0.6), head);
        for k in 0..2 {
            let s = SIDE[k];
            let (arm, leg) = (limb(chest, SHR[k], ELB[k]), limb(hips, HIT[k], TUH[k]));
            let (fore, shin) = (limb(arm, ELB[k], KAM[k]), limb(leg, TUH[k], PAA[k]));
            for b in s..s + 27 {
                match b - s {
                    ARM | ARMT => set(b, SHR[k], arm, arm),
                    FORE | FORET => set(b, ELB[k], fore, fore),
                    n if (HAND..THIGH).contains(&n) => set(b, KAM[k], fore, fore),
                    THIGH | THIGHT => set(b, HIT[k], leg, leg),
                    SHIN => set(b, TUH[k], shin, shin),
                    n if n > SHIN => set(b, PAA[k], shin, shin),
                    _ => set(b, CHE, chest, chest),
                }
            }
        }
        let q = arc(self.gun0.rotation * Vec3::NEG_Z, self.gun[1] - self.gun[0]) * self.gun0.rotation;
        let gun = Transform { translation: self.gun[0].lerp(self.gun[1], 0.42) - base, rotation: q, scale: Vec3::ONE };
        let _ = N;
        (out, gun)
    }
}
/// Ilabas ang isang punto sa lupa, pader at sasakyan, na may kaskas.
fn solid(p: &mut Vec3, q: &mut Vec3, r: f32, w: &World, cars: &[Car]) {
    let push = w.push(*p, r, p.y - r * 0.4, p.y + r * 0.6);
    // manipis na tuntungan lang: huwag itulak palabas ng hagdan
    let y = w.floor(*p, r * 0.5, p.y + 0.14);
    if p.y < y + r {
        p.y = y + r;
        let v = *p - *q;
        *q = *p - Vec3::new(v.x * 0.80, if v.y < 0.0 { v.y * -0.12 } else { v.y }, v.z * 0.80);
    } else if push != Vec2::ZERO {
        let n = Vec3::new(push.x, 0.0, push.y);
        *p += n;
        let v = *p - *q;
        let d = n.normalize_or_zero();
        *q = *p - (v - d * v.dot(d).min(0.0) * 1.2) * 0.92;
    }
    for c in cars {
        if let Some(n) = c.bump(p.with_y(p.y - 0.05), 0.1) {
            *p += n * 0.5;
            // dinadala ng tumatakbong sasakyan
            *q = q.lerp(*p - c.vel() * H, 0.35);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::{Grips, PoseIn, Rest, solve};
    /// Hindi sumasabog ang kuwenta, hindi humahaba ang mga buto, at nakahiga sa lupa sa huli.
    #[test]
    fn body_falls_and_rests() {
        let w = World::isla();
        // payak na balangkas na kasukat ng tao
        let mut g = [(Vec3::ZERO, Quat::IDENTITY); N];
        for (b, v) in [(0, [0.0, 0.93, 0.0]), (1, [0.0, 1.05, 0.0]), (2, [0.0, 1.22, 0.0]), (3, [0.0, 1.46, 0.0]), (4, [0.0, 1.56, -0.02])] {
            g[b].0 = Vec3::from(v);
        }
        for k in 0..2 {
            let m = if k == 0 { 1.0 } else { -1.0 };
            let at = |n: usize| match n { 0 => [0.03, 1.40, 0.0], 1 => [0.12, 1.40, 0.0], 2 => [0.17, 1.40, 0.0], 3 => [0.26, 1.30, 0.0], 4 => [0.36, 1.18, 0.01], 5 => [0.44, 1.10, -0.02], 6 => [0.53, 1.0, -0.04], 22 => [0.09, 0.90, 0.0], 23 => [0.095, 0.70, 0.0], 24 => [0.10, 0.49, 0.0], 25 => [0.11, 0.09, 0.02], 26 => [0.12, 0.03, -0.10], n => [0.55 + n as f32 * 0.003, 0.95, -0.05] };
            for n in 0..27 {
                let v = at(n);
                g[SIDE[k] + n].0 = Vec3::new(v[0] * m, v[1], v[2]);
            }
        }
        let rest = Rest(g);
        let grips = Grips::default();
        let (pose, gun, _) = solve(&rest, &grips.get(false, WeaponId::Ar4), &grips.get(false, WeaponId::Ar4), &PoseIn::default(), &|_, _| 0.0);
        let mut far = 0.0f32;
        for n in 0..24 {
            let a = n as f32 * 0.7;
            let at = Vec3::new(82.0 + a.cos() * 9.0, 0.0, 196.0 + n as f32 * 1.5);
            let at = at.with_y(w.floor(at, 0.2, w.height(at.x, at.z) + 0.6));
            let r = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(a));
            let world: Joints = std::array::from_fn(|b| (r.transform_point(pose[b].0), r.rotation * pose[b].1));
            let mut rag = Rag::new(world, r * gun, Vec3::new(a.sin() * 4.0, 0.0, 1.0), r.rotation * Vec3::NEG_Z);
            let start = rag.p[PEL];
            match n % 3 {
                0 => rag.blast(&Sabog { at: at + Vec3::new(1.2 * a.cos(), 0.1, 1.2 * a.sin()), size: 1.0, age: 0.0 }),
                1 => rag.hit(Tulak { dir: Vec3::X, speed: 5.0, head: n % 2 == 0 }),
                _ => {}
            }
            for _ in 0..60 * 9 {
                rag.step(1.0 / 60.0, &w, &[]);
            }
            if n % 3 == 0 {
                far = far.max(rag.p[PEL].distance(start));
            }
            for (a, b, l, k) in &rag.links {
                let d = rag.p[*a].distance(rag.p[*b]);
                assert!(d.is_finite() && (*k < 1.0 || (d - l).abs() < l * 0.12 + 0.01), "buto {a}-{b}: {l} -> {d}");
            }
            for k in 0..P {
                assert!(rag.p[k].y > w.height(rag.p[k].x, rag.p[k].z) - 0.02, "lumubog sa lupa {k}");
            }
            let low = rag.p[HEA].y - w.floor(rag.p[HEA], 0.05, rag.p[HEA].y);
            assert!(low < 0.75, "hindi humiga: ulo sa {low}");
            assert!(rag.pose().0.iter().all(|j| j.0.is_finite() && j.1.is_finite()));
        }
        println!("pinakamalayong talsik sa granada: {far:.1} m");
        assert!(far > 1.5 && far < 16.0);
    }
}
