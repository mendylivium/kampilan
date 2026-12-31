//! Buhok na gumagalaw: bawat hibla ay may kadena ng mga buto na sumusunod sa ulo, naiiwan sa takbo at talon,
//! nililipad ng hangin, at hindi tumatagos sa ulo, batok, likod at balikat.
use crate::rig::{ARM, CHEST, HEAD, Joints, NECK, Rest, SIDE};
use crate::settings::Settings;
use crate::soldiers::Soldier;
use crate::view::MainCam;
use bevy::prelude::*;

/// Mga butong sinusundan ng buhok, sa lugar ng tauhan: ulo, leeg, dibdib, dalawang balikat.
/// Ang ikot ay mula sa tindig na nakatayo (walang ikot = +Y taas, -Z harap), hindi ang sariling hilig ng buto.
pub type Katawan = [(Vec3, Quat); 5];
pub fn katawan(p: &Joints, rest: &Rest) -> Katawan {
    [HEAD, NECK, CHEST, SIDE[0] + ARM, SIDE[1] + ARM].map(|b| (p[b].0, p[b].1 * rest.0[b].1.inverse()))
}

#[derive(Clone, Copy, PartialEq)]
enum Uri {
    /// Nakapusod o nakalaylay sa likod.
    Mahaba,
    /// Sa gilid ng mukha.
    Gilid,
    /// Sa noo: bahagyang gumagalaw lang.
    Noo,
}
pub struct Kadena {
    uri: Uri,
    e: Vec<Entity>,
    /// Sariling hilig ng buto ng ulo sa pahinga.
    ulo: Quat,
    /// Ikot ng bawat buto at mga dugtungan nito, kaugnay ng ulo, sa mga axis ng tauhan.
    rot: Vec<Quat>,
    joint: Vec<Vec3>,
    /// Gaano sumusunod ang bawat buto sa hilig ng likod sa halip na sa ulo.
    likod: Vec<f32>,
    /// Pinakamalapit na puwedeng ilapit ng bawat dugtungan sa bawat harang. Ang nasa mukha ay hindi lumalapit nang higit sa pahinga.
    luwag: Vec<[f32; 4]>,
    p: Vec<Vec3>,
    v: Vec<Vec3>,
    dati: Vec<Vec3>,
    buhay: bool,
}

/// Layo at direksyon ng tulak sa bawat harang: ulo, leeg, likod, balikat.
fn layo(p: Vec3, k: &Katawan) -> [(f32, Vec3); 4] {
    const LAYO: (f32, Vec3) = (9.0, Vec3::ZERO);
    let seg = |a: Vec3, b: Vec3| {
        let d = b - a;
        let q = a + d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        ((p - q).length(), (p - q).normalize_or_zero())
    };
    let c = k[0].0 + k[0].1 * SENTRO;
    // likod: patayong silindro hanggang ibaba ng batok; palikod at patagilid lang ang tulak, hindi pataas
    let (up, rear) = (k[2].1 * Vec3::Y, k[2].1 * Vec3::Z);
    let rel = p - k[2].0;
    let taas = (k[1].0 - k[2].0).dot(up) - 0.02;
    let t = rel.dot(up);
    let likod = if t > taas || t < -0.35 { LAYO } else {
        let flat = rel - up * t;
        // papanipis sa itaas para walang biglang talon
        (flat.length() + 0.10 * (1.0 - (taas - t) / 0.08).max(0.0), (flat + rear * 0.05).normalize_or(rear))
    };
    // balikat: ang bahagi lang na lampas sa leeg
    let d = k[4].0 - k[3].0;
    let u = (p - k[3].0).dot(d) / d.length_squared().max(1e-6);
    let balikat = if u > 0.28 && u < 0.72 { LAYO } else { seg(k[3].0, k[4].0) };
    [seg(c, c + Vec3::splat(1e-4)), seg(k[1].0, k[0].0), likod, balikat]
}
/// Gitna ng bungo mula sa buto ng ulo.
const SENTRO: Vec3 = Vec3::new(0.0, 0.112, -0.012);
/// Taas ng gilid ng helmet sa batok, mula sa buto ng ulo.
const GILID: f32 = 0.045;
const KAPAL: [f32; 4] = [0.100, 0.064, 0.112, 0.068];
const BIGAT: Vec3 = Vec3::new(0.0, -9.8, 0.0);

/// Hanapin ang mga kadena sa ilalim ng tauhan. Pangalan ng buto: buhok_KADENA_BILANG_HABA(mm).
pub fn hanapin(root: Entity, kids: &Query<&Children>, data: &Query<(&Name, &Transform, &ChildOf)>, rest: &Rest) -> Vec<Kadena> {
    let mut all: Vec<(String, usize, f32, Entity, Transform)> = vec![];
    for d in kids.iter_descendants(root) {
        let Ok((n, t, _)) = data.get(d) else { continue };
        let Some(x) = n.as_str().strip_prefix("buhok_") else { continue };
        // "b_0_75", o "b_0_75.001" kapag naulit
        let mut it = x.split('.').next().unwrap_or(x).split('_');
        let (Some(k), Some(i), Some(l)) = (it.next(), it.next().and_then(|i| i.parse().ok()), it.next().and_then(|l| l.parse::<f32>().ok())) else { continue };
        all.push((k.to_string(), i, l / 1000.0, d, *t));
    }
    all.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    let body = katawan(&rest.0, rest);
    let ulo = rest.0[HEAD].1;
    let mut out: Vec<Kadena> = vec![];
    for g in all.chunk_by(|a, b| a.0 == b.0) {
        let uri = if g[0].0.starts_with('n') { Uri::Noo } else if g[0].0.starts_with('g') { Uri::Gilid } else { Uri::Mahaba };
        let (mut t, mut rot, mut joint) = (Transform::from_rotation(ulo), vec![], vec![]);
        for x in g {
            t = t * x.4;
            rot.push(t.rotation);
            joint.push(t.translation);
        }
        joint.push(t.translation + t.rotation * Vec3::Y * g[g.len() - 1].2);
        let luwag = joint.iter().map(|j| { let d = layo(body[0].0 + body[0].1 * *j, &body); std::array::from_fn(|i| if i < 2 && uri != Uri::Mahaba { d[i].0 * 0.985 } else { KAPAL[i].min(d[i].0 * 0.97) }) }).collect();
        let n = joint.len();
        let likod = (0..n).map(|i| if uri == Uri::Mahaba { sunod(i, n) } else { 0.0 }).collect();
        out.push(Kadena { uri, ulo, e: g.iter().map(|x| x.3).collect(), rot, joint, likod, luwag, p: vec![Vec3::ZERO; n], v: vec![Vec3::ZERO; n], dati: vec![Vec3::ZERO; n], buhay: false });
    }
    out
}

/// Ang dulo ng mahabang buhok ay nakapatong sa likod, kaya kasabay ng katawan kapag yumuko o dumapa.
fn sunod(i: usize, n: usize) -> f32 {
    ((i as f32 / (n - 1) as f32 - 0.15) / 0.85).max(0.0).powf(1.1) * 0.80
}

impl Kadena {
    /// Isang frame ng galaw. `k` = katawan sa mundo, `ihip` = hangin, `kapal` = dagdag na kapal ng likod (vest, bag).
    fn hakbang(&mut self, dt: f32, k: &Katawan, ihip: Vec3, kapal: f32, helmet: bool) {
        let n = self.joint.len();
        let (hp, hq) = k[0];
        // hugis sa pahinga: bawat buto ay unti-unting lumilipat mula sa hilig ng ulo papunta sa hilig ng likod
        let mut goal = vec![hp + hq * self.joint[0]];
        for i in 1..n {
            let s = if helmet && self.joint[i].y > GILID { 0.0 } else { self.likod[i] };
            goal.push(goal[i - 1] + hq.slerp(k[2].1, s) * (self.joint[i] - self.joint[i - 1]));
        }
        // bagong sulpot o biglang lipat ng lugar: magsimula ulit sa pahinga
        if !self.buhay || goal[0].distance_squared(self.dati[0]) > 4.0 {
            (self.p, self.dati, self.buhay) = (goal.clone(), goal.clone(), true);
            self.v.fill(Vec3::ZERO);
            // pumirmi muna bago unang makita
            for _ in 0..24 {
                self.hakbang(1.0 / 30.0, k, ihip, kapal, helmet);
            }
        }
        let (w0, w1, sagad, drag) = match self.uri {
            Uri::Mahaba => (9.0, 2.6, 1.9, 1.9),
            Uri::Gilid => (11.0, 5.0, 0.95, 1.6),
            Uri::Noo => (19.0, 19.0, 0.26, 1.3),
        };
        // sa tuwid na katawan ay balanse na ang buhok; mas humihila pababa ang bigat habang nakahilig
        let steps = (dt * 90.0).ceil().clamp(1.0, 6.0) as usize;
        let h = dt / steps as f32;
        for s in 0..steps {
            let f = (s + 1) as f32 / steps as f32;
            self.p[0] = self.dati[0].lerp(goal[0], f);
            for i in 1..n {
                let u = (i - 1) as f32 / (n - 2).max(1) as f32;
                let w = w0 + (w1 - w0) * u;
                let hila = BIGAT * (1.0 - (hq.slerp(k[2].1, self.likod[i]) * Vec3::Y).y) * 0.8;
                let g = self.dati[i].lerp(goal[i], f);
                let gv = (goal[i] - self.dati[i]) / dt;
                if helmet && self.joint[i].y > GILID {
                    // nakaipit sa loob ng helmet: sumasabay lang sa ulo
                    (self.p[i], self.v[i]) = (g, gv.clamp_length_max(40.0));
                    continue;
                }
                let rel = (ihip - self.v[i]).clamp_length_max(8.0);
                let a = (g - self.p[i]) * w * w - (self.v[i] - gv) * 0.55 * w + hila * 0.9 + rel * drag;
                self.v[i] += a.clamp_length_max(400.0) * h;
                let was = self.p[i];
                let mut p = was + self.v[i] * h;
                // haba ng buto, sagad na baluktot, at mga harang
                let up = self.p[i - 1];
                let len = self.joint[i].distance(self.joint[i - 1]);
                let base = (g - self.dati[i - 1].lerp(goal[i - 1], f)).normalize_or(Vec3::NEG_Y);
                for _ in 0..2 {
                    for (j, (d, out)) in layo(p, k).into_iter().enumerate() {
                        let r = self.luwag[i][j] + if j == 2 { kapal } else { 0.0 };
                        // unti-unti ang tulak para hindi bumaligtad
                        if d < r { p += out * (r - d).min(0.012) }
                    }
                    let mut d = (p - up).normalize_or(base);
                    let an = d.angle_between(base);
                    if an > sagad {
                        let q = Quat::from_rotation_arc(base, d);
                        d = Quat::IDENTITY.slerp(q, sagad / an) * base;
                    }
                    p = up + d * len;
                }
                self.v[i] = ((p - was) / h).clamp_length_max(40.0);
                self.p[i] = p;
            }
        }
        self.dati = goal;
    }
    fn isulat(&self, hq: Quat, nodes: &mut Query<&mut Transform, Without<Soldier>>) {
        let mut up = hq * self.ulo;
        for (i, e) in self.e.iter().enumerate() {
            let base = (hq * (self.joint[i + 1] - self.joint[i])).normalize_or(Vec3::NEG_Y);
            let q = Quat::from_rotation_arc(base, (self.p[i + 1] - self.p[i]).normalize_or(base)) * hq * self.rot[i];
            if let Ok(mut t) = nodes.get_mut(*e) {
                t.rotation = (up.inverse() * q).normalize();
            }
            up = q;
        }
    }
    fn pahinga(&mut self, nodes: &mut Query<&mut Transform, Without<Soldier>>) {
        self.buhay = false;
        let mut up = self.ulo;
        for (e, q) in self.e.iter().zip(&self.rot) {
            if let Ok(mut t) = nodes.get_mut(*e) {
                t.rotation = up.inverse() * *q;
            }
            up = *q;
        }
    }
}

pub fn galaw(time: Res<Time>, s: Res<Settings>, cam: Query<&GlobalTransform, With<MainCam>>, mut q: Query<(&mut Soldier, &Transform, &Visibility)>, mut nodes: Query<&mut Transform, Without<Soldier>>) {
    let dt = time.delta_secs().clamp(1e-3, 0.06);
    let now = time.elapsed_secs_wrapped();
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    for (mut c, t, vis) in &mut q {
        if c.buhok.is_empty() {
            continue;
        }
        if !s.fx.hair || *vis == Visibility::Hidden || t.translation.distance_squared(eye) > 48.0 * 48.0 {
            for k in c.buhok.iter_mut().filter(|k| k.buhay) {
                k.pahinga(&mut nodes);
            }
            continue;
        }
        let body = c.katawan.map(|(p, r)| (t.transform_point(p), t.rotation * r));
        // mahinang simoy na pabago-bago
        let f = now * 0.9 + c.id as f32;
        let gust = 0.7 + 0.9 * (f * 0.37).sin().abs() * (0.6 + 0.4 * (f * 2.3).sin());
        let ihip = Vec3::new(0.9, 0.05 * (f * 3.1).sin(), 0.45 + 0.3 * (f * 1.7).sin()) * gust + c.ihip;
        let (kapal, helmet) = (c.kapal_ng_likod(), c.helmet());
        for k in &mut c.buhok {
            k.hakbang(dt, &body, ihip, kapal, helmet);
            k.isulat(body[0].1, &mut nodes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ponytail() -> (Kadena, Katawan) {
        let joint: Vec<Vec3> = (0..7).map(|i| Vec3::new(0.0, 0.17 - 0.08 * i as f32, 0.14)).collect();
        let k: Katawan = [(Vec3::new(0.0, 1.55, 0.0), Quat::IDENTITY), (Vec3::new(0.0, 1.45, 0.02), Quat::IDENTITY), (Vec3::new(0.0, 1.20, 0.0), Quat::IDENTITY), (Vec3::new(0.16, 1.40, 0.0), Quat::IDENTITY), (Vec3::new(-0.16, 1.40, 0.0), Quat::IDENTITY)];
        let luwag = joint.iter().map(|j| { let d = layo(k[0].0 + *j, &k); std::array::from_fn(|i| KAPAL[i].min(d[i].0 * 0.97)) }).collect();
        (Kadena { uri: Uri::Mahaba, ulo: Quat::IDENTITY, e: vec![], rot: vec![], luwag, likod: (0..7).map(|i| sunod(i, 7)).collect(), p: vec![Vec3::ZERO; 7], v: vec![Vec3::ZERO; 7], dati: vec![Vec3::ZERO; 7], buhay: false, joint }, k)
    }
    fn lipat(k: &Katawan, d: Vec3) -> Katawan { k.map(|(p, q)| (p + d, q)) }
    #[test]
    fn hair_rests_trails_and_settles() {
        for fps in [30.0, 60.0, 144.0] {
            let dt = 1.0 / fps;
            let (mut h, k) = ponytail();
            for _ in 0..(2.0 * fps) as i32 { h.hakbang(dt, &k, Vec3::ZERO, 0.0, false) }
            let dulo = |h: &Kadena, x: Vec3| h.p[6] - (k[0].0 + h.joint[6] + x);
            assert!(dulo(&h, Vec3::ZERO).length() < 0.02, "hindi nakapirmi: {:?}", dulo(&h, Vec3::ZERO));
            // takbo pasulong (-Z) nang 6 m/s: naiiwan sa likod ang dulo
            let mut z = 0.0;
            for _ in 0..(1.5 * fps) as i32 { z -= 6.0 * dt; h.hakbang(dt, &lipat(&k, Vec3::Z * z), Vec3::ZERO, 0.0, false) }
            let d = dulo(&h, Vec3::Z * z);
            assert!(d.z > 0.12 && d.length() < 0.6, "{fps} fps: hindi naiwan {d}");
            for i in 1..7 { assert!((h.p[i].distance(h.p[i - 1]) - 0.08).abs() < 1e-3) }
            // hinto: bumabalik
            for _ in 0..(4.5 * fps) as i32 { h.hakbang(dt, &lipat(&k, Vec3::Z * z), Vec3::ZERO, 0.0, false) }
            assert!(dulo(&h, Vec3::Z * z).length() < 0.02, "{fps} fps: hindi bumalik {:?}", (0..7).map(|i| h.p[i] - (k[0].0 + h.joint[i] + Vec3::Z * z)).collect::<Vec<_>>());
        }
    }
    #[test]
    fn hair_stays_out_of_the_body_and_hangs_down() {
        let (mut h, k) = ponytail();
        // nakadapa: paikot pasulong ang buong katawan; umiihip din papunta sa likod ng ulo
        let q = Quat::from_rotation_x(-1.4);
        let k2 = k.map(|(p, r)| (q * (p - Vec3::Y) + Vec3::Y * 0.3, q * r));
        for _ in 0..180 { h.hakbang(1.0 / 60.0, &k2, Vec3::new(0.0, -6.0, 0.0), 0.0, false) }
        for (i, p) in h.p.iter().enumerate().skip(1) {
            for (j, (d, _)) in layo(*p, &k2).into_iter().enumerate() { assert!(d > h.luwag[i][j] - 0.03, "tumagos {i} {j} {d}") }
            assert!(p.is_finite());
        }
        // may helmet: ang bahaging nasa loob nito ay hindi humihiwalay sa ulo
        for _ in 0..60 { h.hakbang(1.0 / 60.0, &k2, Vec3::X * 5.0, 0.03, true) }
        for i in (0..7).filter(|i| h.joint[*i].y > GILID) { assert!(h.p[i].distance(k2[0].0 + k2[0].1 * h.joint[i]) < 1e-3) }
        // biglang lipat ng lugar: walang talsik
        h.hakbang(1.0 / 60.0, &lipat(&k, Vec3::X * 50.0), Vec3::ZERO, 0.0, false);
        assert!(h.p[6].distance(k[0].0 + h.joint[6] + Vec3::X * 50.0) < 0.05);
    }
    #[test]
    fn prone_hair_lies_on_the_back() {
        for helmet in [false, true] {
            let (mut h, k) = ponytail();
            // nakadapa: pahiga ang dibdib at leeg, nakatingin pa rin pasulong ang ulo
            let q = Quat::from_rotation_x(-1.45);
            let mut b = k.map(|(p, r)| (q * (p - k[2].0) + Vec3::Y * 0.3, q * r));
            b[0] = (b[1].0 + Vec3::new(0.0, 0.07, -0.07), Quat::from_rotation_x(-0.1));
            for _ in 0..240 { h.hakbang(1.0 / 60.0, &b, Vec3::ZERO, 0.02, helmet) }
            println!("helmet {helmet} {:.2?}", h.p);
            assert!(h.p[6].y < b[0].0.y + 0.12 && h.p[6].z > b[0].0.z + 0.2, "nakatayo ang buhok: {}", h.p[6]);
        }
    }
}
