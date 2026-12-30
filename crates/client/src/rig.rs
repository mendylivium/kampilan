//! Kalansay ng mga tauhan: tindig, lakad, takbo, hawak ng baril (bawat daliri), talon, parachute, langoy at tumba.
//! Lahat ay kinukuwenta rito mula sa ilang numero; walang nakaimbak na animation maliban sa siklo ng lakad (gait.rs).
use crate::gait::{Gait, RUN as JOG, WALK};
use bevy::prelude::*;
use shared::{HANG, RUN, Ride, WeaponId};
use std::collections::HashMap;

pub const N: usize = 59;
/// Unang buto ng bawat panig (kanan, kaliwa), at mga pwesto mula roon.
pub const SIDE: [usize; 2] = [5, 32];
const CLAV: usize = 0;
const SHO: usize = 1;
pub const ARM: usize = 2;
pub const ARMT: usize = 3;
pub const FORE: usize = 4;
pub const FORET: usize = 5;
pub const HAND: usize = 6;
const FINGER: usize = 7;
pub const THIGH: usize = 22;
pub const THIGHT: usize = 23;
pub const SHIN: usize = 24;
const FOOT: usize = 25;
const TOE: usize = 26;

pub fn bone_names() -> Vec<String> {
    let mut v: Vec<String> = ["pelvis", "spine", "chest", "neck", "head"].map(String::from).to_vec();
    for s in ["r", "l"] {
        v.extend(["clav", "sho", "arm", "armt", "fore", "foret", "hand"].map(|b| format!("{b}_{s}")));
        for f in 1..6 {
            v.extend((1..4).map(|i| format!("f{f}{i}_{s}")));
        }
        v.extend(["thigh", "thight", "shin", "foot", "toe"].map(|b| format!("{b}_{s}")));
    }
    v
}
/// Magulang ng buto; 99 kung ugat.
pub fn parent(b: usize) -> usize {
    match b {
        0 => 99,
        1..5 => b - 1,
        _ => {
            let s = if b >= SIDE[1] { SIDE[1] } else { SIDE[0] };
            match b - s {
                CLAV => 2,
                k @ 1..7 => s + k - 1,
                k @ 7..22 => if (k - FINGER) % 3 == 0 { s + HAND } else { b - 1 },
                THIGH => 0,
                _ => b - 1,
            }
        }
    }
}

pub type Joints = [(Vec3, Quat); N];
#[derive(Clone)]
pub struct Rest(pub Joints);

#[derive(Clone, Copy)]
pub struct Grip {
    p: Vec3,
    q: Quat,
    f: [Quat; 15],
}
#[derive(Clone, Copy, Default)]
pub struct Hold {
    r: Option<Grip>,
    l: Option<Grip>,
    m: Option<Grip>,
}
/// Hawak ng bawat baril, kinuwenta ng tools/blender/grips.py. Index: babae ba, tapos ang armas.
#[derive(Resource)]
pub struct Grips([HashMap<WeaponId, Hold>; 2]);
impl Default for Grips {
    fn default() -> Self {
        #[derive(serde::Deserialize)]
        struct Raw {
            p: [f32; 3],
            q: [f32; 4],
            f: Vec<[f32; 4]>,
        }
        let mut raw: HashMap<String, HashMap<String, HashMap<String, Raw>>> = serde_json::from_str(include_str!("../../../assets/grips.json")).expect("grips.json");
        Grips(["m", "f"].map(|s| {
            let mut g = raw.remove(s).unwrap_or_default();
            armas().map(|w| {
                let mut h = g.remove(w.stats().file).unwrap_or_default();
                let mut get = |k: &str| h.remove(k).map(|r| Grip { p: r.p.into(), q: Quat::from_array(r.q).normalize(), f: std::array::from_fn(|i| Quat::from_array(r.f[i]).normalize()) });
                (w, Hold { r: get("r"), l: get("l"), m: get("m") })
            }).collect()
        }))
    }
}
impl Grips {
    pub fn get(&self, female: bool, w: WeaponId) -> Hold {
        self.0[female as usize][&w]
    }
}

/// Lahat ng may modelong hawak: pati ang machine gun ng tanke at ang controller ng drone.
pub fn armas() -> impl Iterator<Item = WeaponId> {
    WeaponId::ALL.into_iter().chain([WeaponId::Kal50, WeaponId::Drone])
}

pub struct Marks {
    pub muzzle: Vec3,
    pub sight: Vec3,
    /// Puwit ng baril sa balikat.
    pub butt: f32,
    pub optic: bool,
}
/// Kapareho ng mga marker sa tools/blender/guns.py (y pasulong, z pataas), inilipat sa axes ng laro.
pub fn marks(w: WeaponId) -> Marks {
    let m = |a: [f32; 3], s: [f32; 3], butt: f32, optic: bool| Marks { muzzle: Vec3::new(a[0], a[2], -a[1]), sight: Vec3::new(s[0], s[2], -s[1]), butt, optic };
    match w {
        WeaponId::Kal50 => m([0., 1.085, 0.010], [0., -0.134, 0.104], 0.30, false),
        WeaponId::Drone => m([0., 0.05, 0.], [0., 0., 0.05], 0.0, false),
        WeaponId::Kanyon => m([0., 0., 0.], [0., 0., 0.], 0.3, false),
        WeaponId::Ar4 => m([0., 0.52, 0.036], [0., -0.02, 0.093], 0.305, true),
        WeaponId::Rk7 => m([0., 0.56, 0.018], [0., -0.02, 0.0835], 0.345, false),
        WeaponId::Sm9 => m([0., 0.282, 0.024], [0., -0.025, 0.093], 0.262, true),
        WeaponId::Lr7 => m([0., 0.69, 0.028], [0., -0.16, 0.083], 0.415, false),
        WeaponId::P12 => m([0., 0.135, 0.033], [0., -0.05, 0.0555], 0.0, false),
        WeaponId::Vk12 => m([0., 0.59, 0.036], [0., -0.02, 0.0745], 0.35, false),
        WeaponId::Mg5 => m([0., 0.67, 0.030], [0., -0.04, 0.094], 0.345, false),
        WeaponId::Dm14 => m([0., 0.64, 0.030], [0., -0.11, 0.096], 0.318, false),
        WeaponId::Au5 => m([0., 0.485, 0.028], [0., -0.05, 0.127], 0.369, true),
        WeaponId::K30 => m([0., 0.782, 0.031], [0., 0.01, 0.0688], 0.326, false),
        WeaponId::S38 => m([0., 0.13, 0.040], [0., -0.05, 0.0575], 0.0, false),
        WeaponId::Rpg => m([0., 0.47, 0.064], [0., -0.06, 0.1425], 0.285, false),
        WeaponId::Mortar => m([0., 0.40, 0.082], [0., -0.05, 0.165], 0.31, false),
        WeaponId::Bolo => m([0., 0.4, 0.], [0., 0., 0.05], 0.0, false),
        WeaponId::Balisong => m([0., 0.11, 0.], [0., 0., 0.03], 0.0, false),
        WeaponId::Molotov => m([0., 0., 0.16], [0., 0., 0.05], 0.0, false),
        WeaponId::Frag | WeaponId::Smoke => m([0., 0.05, 0.], [0., 0., 0.05], 0.0, false),
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Act {
    #[default]
    Walk,
    Fall,
    Chute,
    Swim,
}

#[derive(Clone, Copy)]
pub struct PoseIn {
    pub fwd: f32,
    pub side: f32,
    pub phase: f32,
    pub crouch: f32,
    pub pitch: f32,
    pub air: bool,
    /// 0 buhay, 1 nakahandusay
    pub dead: f32,
    /// Paraan ng pagtumba (0-2).
    pub way: u8,
    pub kick: f32,
    pub aim: f32,
    pub sprint: f32,
    /// 0-1 habang nagre-reload, negatibo kung hindi.
    pub reload: f32,
    pub heal: bool,
    /// Nakadown: gumagapang na walang hawak.
    pub down: bool,
    /// Hilig ng motor sa liko; nananatiling halos patayo ang ulo.
    pub lean: f32,
    pub act: Act,
    /// 0-1: nakadapa, at tumatawid sa bintana o railing.
    pub prone: f32,
    pub vault: f32,
    /// Gaano na ang pag-akyat (0-1), at kung nasaan ang hahawakang gilid mula sa ugat ng tauhan.
    pub climb: f32,
    pub ledge: Vec3,
    /// Ibinabato: bwelo (0-1), at gaano na katagal mula nang bitawan (1 = tapos na).
    pub wind: f32,
    pub toss: f32,
    /// Nakaupo sa sasakyan: uri, upuan, at ikot ng tingin mula sa harap ng upuan.
    pub ride: Option<(Ride, u8, f32)>,
    pub time: f32,
    pub weapon: WeaponId,
}
impl Default for PoseIn {
    fn default() -> Self {
        PoseIn { fwd: 0.0, side: 0.0, phase: 0.0, crouch: 0.0, pitch: 0.0, air: false, dead: 0.0, way: 0, kick: 0.0, aim: 0.0, sprint: 0.0, reload: -1.0, heal: false, down: false, lean: 0.0, act: Act::Walk, prone: 0.0, vault: 0.0, climb: 0.0, ledge: Vec3::new(0.0, 1.0, -0.5), wind: 0.0, toss: 1.0, ride: None, time: 0.0, weapon: WeaponId::Ar4 }
    }
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
pub fn pulse(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth(((t - a) / (b - a)).clamp(0.0, 1.0).min(((d - t) / (d - c)).clamp(0.0, 1.0)))
}
fn sample(t: &[f32; 24], ph: f32) -> f32 {
    let x = (ph / std::f32::consts::TAU).rem_euclid(1.0) * 24.0;
    let (i, f) = (x as usize % 24, x.fract());
    t[i] + (t[(i + 1) % 24] - t[i]) * f
}
fn sample3(t: &[[f32; 3]; 24], ph: f32) -> [f32; 3] {
    let x = (ph / std::f32::consts::TAU).rem_euclid(1.0) * 24.0;
    let (i, f) = (x as usize % 24, x.fract());
    std::array::from_fn(|c| t[i][c] + (t[(i + 1) % 24][c] - t[i][c]) * f)
}
/// Metro bawat buong siklo (dalawang hakbang).
pub fn stride(speed: f32, leg: f32) -> f32 {
    leg * (1.05 + 0.44 * speed).clamp(1.1, 3.6)
}
/// Two-bone IK: posisyon ng siko o tuhod, at ng aktwal na dulo.
fn joint(a: Vec3, t: Vec3, l1: f32, l2: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = t - a;
    let len = d.length().clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.9985);
    let n = d.normalize_or(Vec3::NEG_Y);
    let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let side = (pole - n * pole.dot(n)).normalize_or(Vec3::Z);
    (a + n * x + side * h, a + n * len)
}
/// Balangkas ng isang buto: direksyon nito at ang bisagra ng siko o tuhod.
fn frame(dir: Vec3, hinge: Vec3) -> Quat {
    let d = dir.normalize_or(Vec3::NEG_Y);
    let h = (hinge - d * hinge.dot(d)).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(d, h, d.cross(h)))
}
/// Bahagi ng ikot na nakapaligid lang sa axis.
fn twist(q: Quat, ax: Vec3) -> f32 {
    let a = 2.0 * Vec3::new(q.x, q.y, q.z).dot(ax).atan2(q.w);
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

struct Build<'a> {
    r: &'a Joints,
    p: [Vec3; N],
    q: [Quat; N],
}
impl Build<'_> {
    fn new(r: &Rest) -> Build<'_> {
        Build { r: &r.0, p: std::array::from_fn(|i| r.0[i].0), q: [Quat::IDENTITY; N] }
    }
    fn rest(&self, b: usize) -> Vec3 {
        self.r[b].0
    }
    fn len(&self, a: usize, b: usize) -> f32 {
        self.rest(a).distance(self.rest(b))
    }
    fn place(&mut self, b: usize) {
        let a = parent(b);
        self.p[b] = self.p[a] + self.q[a] * (self.rest(b) - self.rest(a));
    }
    /// Bisagra ng dalawang-butong galamay sa rest pose.
    fn hinge0(&self, a: usize, m: usize, e: usize) -> Vec3 {
        let n = (self.rest(e) - self.rest(a)).normalize();
        let s = self.rest(m) - self.rest(a);
        n.cross(s - n * s.dot(n)).normalize()
    }
    /// Braso mula balikat hanggang dulo ng mga daliri.
    fn arm(&mut self, k: usize, wrist: Vec3, hand: Quat, fingers: &[Quat; 15], pole: Vec3, shrug: Vec3) {
        let s = SIDE[k];
        let m = if k == 0 { 1.0 } else { -1.0 };
        let (l1, l2) = (self.len(s + ARM, s + FORE), self.len(s + FORE, s + HAND));
        // clavicle: umaabante at umaangat ayon sa inaabot
        self.q[s + CLAV] = self.q[2] * Quat::from_rotation_y(shrug.z * m) * Quat::from_rotation_z(shrug.y * m);
        self.place(s + CLAV);
        self.q[s + SHO] = self.q[s + CLAV];
        self.place(s + SHO);
        self.place(s + ARM);
        let dir0 = (self.rest(s + FORE) - self.rest(s + ARM)).normalize();
        let base = self.q[s + CLAV];
        let mut el = (Vec3::ZERO, Vec3::ZERO);
        for pass in 0..2 {
            el = joint(self.p[s + ARM], wrist, l1, l2, pole);
            if pass == 0 {
                let swing = Quat::from_rotation_arc(base * dir0, (el.0 - self.p[s + ARM]).normalize()) * base;
                self.q[s + SHO] = base.slerp(swing, 0.22);
                self.place(s + ARM);
            }
        }
        let (elbow, end) = el;
        let a = self.p[s + ARM];
        let n = (end - a).normalize_or(Vec3::NEG_Y);
        let out = (pole - n * pole.dot(n)).normalize_or(Vec3::Z);
        let h = n.cross(out);
        let h0 = self.hinge0(s + ARM, s + FORE, s + HAND);
        let du = (elbow - a).normalize();
        let df = (end - elbow).normalize();
        let full = frame(du, h) * frame(dir0, h0).inverse();
        let swing = Quat::from_rotation_arc(base * dir0, du) * base;
        // ang pihit ay unti-unti mula balikat hanggang siko
        let tw = twist(full * swing.inverse(), du);
        self.q[s + ARM] = Quat::from_axis_angle(du, tw * 0.28) * swing;
        self.q[s + ARMT] = Quat::from_axis_angle(du, tw * 0.76) * swing;
        self.place(s + ARMT);
        self.p[s + FORE] = elbow;
        let f0 = (self.rest(s + HAND) - self.rest(s + FORE)).normalize();
        let fore = frame(df, h) * frame(f0, h0).inverse();
        let t = twist(hand * fore.inverse(), df);
        self.q[s + FORE] = Quat::from_axis_angle(df, t * 0.22) * fore;
        self.q[s + FORET] = Quat::from_axis_angle(df, t * 0.68) * fore;
        self.p[s + FORET] = elbow + df * self.len(s + FORE, s + FORET);
        self.p[s + HAND] = end;
        self.q[s + HAND] = hand;
        for i in 0..15 {
            let b = s + FINGER + i;
            self.place(b);
            self.q[b] = hand * fingers[i];
        }
    }
    fn leg(&mut self, k: usize, ankle: Vec3, foot: Quat, toe: f32, pole: Vec3) {
        let s = SIDE[k];
        self.place(s + THIGH);
        let a = self.p[s + THIGH];
        let (l1, l2) = (self.len(s + THIGH, s + SHIN), self.len(s + SHIN, s + FOOT));
        let (knee, end) = joint(a, ankle, l1, l2, pole);
        let n = (end - a).normalize_or(Vec3::NEG_Y);
        let out = (pole - n * pole.dot(n)).normalize_or(Vec3::NEG_Z);
        let h = n.cross(out);
        // halos tuwid ang binti sa rest pose kaya harap ng tuhod ang ginagamit na bisagra
        let n0 = (self.rest(s + FOOT) - self.rest(s + THIGH)).normalize();
        let h0 = n0.cross((Vec3::NEG_Z - n0 * Vec3::NEG_Z.dot(n0)).normalize());
        let d0 = (self.rest(s + SHIN) - self.rest(s + THIGH)).normalize();
        let e0 = (self.rest(s + FOOT) - self.rest(s + SHIN)).normalize();
        let (du, df) = ((knee - a).normalize(), (end - knee).normalize());
        let full = frame(du, h) * frame(d0, h0).inverse();
        let base = self.q[0];
        let swing = Quat::from_rotation_arc(base * d0, du) * base;
        let tw = twist(full * swing.inverse(), du);
        self.q[s + THIGH] = Quat::from_axis_angle(du, tw * 0.4) * swing;
        self.q[s + THIGHT] = Quat::from_axis_angle(du, tw * 0.85) * swing;
        self.place(s + THIGHT);
        self.p[s + SHIN] = knee;
        self.q[s + SHIN] = frame(df, h) * frame(e0, h0).inverse();
        self.p[s + FOOT] = end;
        self.q[s + FOOT] = foot;
        self.place(s + TOE);
        self.q[s + TOE] = foot * Quat::from_rotation_x(toe);
    }
    fn done(self) -> Joints {
        std::array::from_fn(|b| (self.p[b], self.q[b] * self.r[b].1))
    }
}

/// Kamay na walang hawak: bahagyang nakabaluktot ang mga daliri.
fn loose(h: &Hold, k: usize) -> [Quat; 15] {
    let g = if k == 0 { h.r } else { h.l };
    g.map_or([Quat::IDENTITY; 15], |g| g.f.map(|q| Quat::IDENTITY.slerp(q, 0.4)))
}
/// Tuktok ng poste ng machine gun mula sa paa ng gunner ng tanke.
pub const PIHITAN: Vec3 = Vec3::new(0.0, 1.275, -0.46);
fn is_long(w: WeaponId) -> bool {
    w.class() == 0 && w != WeaponId::Drone
}

/// Ibinabalik ang bawat buto, ang baril, at ang usog ng magasin, lahat sa model space.
/// `ground(x, z)` = taas ng tinatapakan kumpara sa ugat ng tauhan.
pub fn solve(rest: &Rest, hold: &Hold, rifle: &Hold, i: &PoseIn, ground: &dyn Fn(f32, f32) -> f32) -> (Joints, Transform, Vec3) {
    if i.act != Act::Walk && i.dead <= 0.0 {
        return airborne(rest, rifle, i);
    }
    if i.prone > 0.0 {
        let p = lying(rest, hold, rifle, i, ground);
        // ang namatay nang nakadapa ay nananatiling nakadapa
        if i.prone >= 1.0 || i.dead > 0.0 && i.prone > 0.4 {
            return p;
        }
        return blend(solve(rest, hold, rifle, &PoseIn { prone: 0.0, crouch: i.crouch.max(i.prone), ..*i }, ground), p, smooth(i.prone));
    }
    if i.vault > 0.0 && i.dead <= 0.0 {
        let a = solve(rest, hold, rifle, &PoseIn { vault: 0.0, air: false, ..*i }, ground);
        return blend(a, over(rest, hold, rifle, i), smooth(i.vault * 1.4));
    }
    if let Some((_, 0, _)) = i.ride
        && i.dead <= 0.0
    {
        return driving(rest, rifle, i);
    }
    // nakasabit sa likod ng jeep: `side` = aling disenyo ng jeep
    let hang = i.ride.filter(|r| r.1 >= HANG && i.dead <= 0.0).map(|r| (r.1, r.2, i.side));
    let steady;
    let i = if hang.is_some() {
        steady = PoseIn { side: 0.0, fwd: 0.0, crouch: 0.10, ..*i };
        &steady
    } else {
        i
    };
    let mut b = Build::new(rest);
    let speed = (i.fwd * i.fwd + i.side * i.side).sqrt();
    let run = (speed / RUN).min(1.5);
    let leg = b.len(SIDE[0] + THIGH, SIDE[0] + SHIN) + b.len(SIDE[0] + SHIN, SIDE[0] + FOOT);
    let d = i.dead.clamp(0.0, 1.0);
    let live = 1.0 - smooth(d * 2.2);
    // halo ng lakad at takbo, at gaano na kalayo sa pagtayo lang
    let jog = ((speed - 2.2) / 1.6).clamp(0.0, 1.0);
    let go = (speed / 1.1).min(1.0) * live;
    let g3 = |f: fn(&Gait) -> &[[f32; 3]; 24], ph: f32| Vec3::from(sample3(f(&WALK), ph)).lerp(Vec3::from(sample3(f(&JOG), ph)), jog);
    let g1 = |f: fn(&Gait) -> &[f32; 24], ph: f32| sample(f(&WALK), ph) * (1.0 - jog) + sample(f(&JOG), ph) * jog;
    let (ahead, side) = if speed > 0.1 { (i.fwd / speed, i.side / speed) } else { (0.0, 0.0) };
    let back = (-ahead).max(0.0);
    let (hips, tors) = (g3(|g| &g.hips, i.phase) * go, g3(|g| &g.chest, i.phase) * go);
    let long = is_long(i.weapon);
    let pistol = i.weapon.class() == 2;
    let (aim, sp) = (smooth(i.aim) * live, smooth(i.sprint) * live);
    let duck = smooth(i.crouch) * live;
    let breath = (i.time * 1.7).sin() * 0.008 * (1.0 - go * 0.6) * live;

    // ---- paa: saan tatapak ----
    let mut feet = [(Vec3::ZERO, Quat::IDENTITY, 0.0f32); 2];
    let mut low = 0.0f32;
    for (k, m) in [(0usize, 1.0f32), (1, -1.0)] {
        let s = SIDE[k];
        let ph = i.phase + if k == 0 { 0.0 } else { std::f32::consts::PI };
        let ankle = b.rest(s + FOOT);
        // nakatayo: kaliwang paa sa harap, kanan sa likod at nakabuka
        let stance = if long || pistol { 0.13 } else { 0.05 };
        let mut foot = Vec3::new(m * (0.125 + 0.03 * duck), ankle.y, ankle.z + m * (stance + 0.11 * duck) + 0.02);
        let mut yaw = -m * 0.16 - if k == 0 { 0.22 } else { 0.02 };
        let mut pitch = 0.0;
        let mut toe = 0.0;
        if k == 0 && duck > 0.0 {
            // nakaluhod nang bahagya: nakaangat ang sakong ng kanang paa
            pitch -= 0.75 * duck;
            foot.y += 0.085 * duck;
            toe += 0.75 * duck;
        }
        let f = g3(|g| &g.foot, ph);
        // haba ng hakbang ayon sa bilis: hindi dumudulas ang paang nakatapak
        let reach = stride(speed, leg) / (leg * (WALK.stride * (1.0 - jog) + JOG.stride * jog)) * (1.0 - 0.2 * duck);
        let up = ((f.y + 0.955 - 0.02 * (1.0 - jog)) * leg).max(0.0) * (1.0 - 0.35 * (1.0 - ahead.abs()) - 0.3 * back);
        let step = Vec3::new(m * (0.115 - 0.035 * jog), ankle.y + up, 0.0) + Vec3::new(side, 0.0, -ahead) * (f.z + 0.06 * jog) * leg * reach;
        foot = foot.lerp(step, go);
        yaw *= 1.0 - 0.75 * go;
        let roll = g1(|g| &g.pitch, ph).clamp(-1.0, 0.55) * go * ahead;
        pitch = pitch * (1.0 - go) + roll;
        // baluktot ang daliri ng paa kapag tumutulak
        toe = toe * (1.0 - go) + (-roll - 0.25).clamp(0.0, 0.7) * (1.0 - (up / 0.08).min(1.0) * 0.6);
        let g = if hang.is_some() { 0.0 } else { ground(foot.x, foot.z) };
        foot.y += g;
        low = low.min(g);
        if i.air {
            foot = Vec3::new(m * 0.13, ankle.y + 0.26, -0.13 * m + 0.05);
            pitch = -0.45;
            toe = 0.1;
        }
        feet[k] = (foot, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch), toe);
    }

    // nakaupo: nakaturo ang binti sa harap ng upuan kahit nakalingon ang katawan
    let sit = i.ride.filter(|r| d <= 0.0 && r.1 < HANG);
    let turn = Quat::from_rotation_y(-i.ride.map_or(0.0, |r| r.2));
    if let Some((k, _, _)) = sit {
        let (y, z, wide) = match k {
            Ride::Jeep => (0.0, -0.42, 0.15),
            Ride::Trike => (0.02, -0.44, 0.15),
            // angkas: nasa apakan sa magkabilang gilid ang paa
            Ride::Motor => (-0.03, -0.24, 0.215),
            Ride::Scoot => (0.02, -0.20, 0.205),
            Ride::Ebike => (-0.055, -0.42, 0.13),
            // nakaupo sa likod ng tanke, nakaunat ang paa sa bakal
            Ride::Tank => (0.30, -0.58, 0.14),
            Ride::Hukay | Ride::Dozer => (0.02, -0.44, 0.15),
        };
        for (k, m) in [(0usize, 1.0f32), (1, -1.0)] {
            feet[k] = (turn * Vec3::new(wide * m, b.rest(SIDE[k] + FOOT).y + y, z + 0.04 * m), turn * Quat::from_rotation_y(-0.15 * m), 0.0);
        }
        low = 0.0;
    }

    // ---- balakang at gulugod ----
    let hip_y = b.rest(0).y - 0.028 - 0.40 * duck + g1(|g| &g.bob, i.phase) * leg * go * 0.8 - 0.035 * run * live + low.max(-0.4);
    let square = if i.weapon == WeaponId::Kal50 { -0.12 } else if i.weapon == WeaponId::Drone { 0.0 } else if long { -0.62 + 0.30 * sp } else if pistol { -0.16 } else { -0.22 };
    let lean = 0.11 * run * ahead.max(-0.3) + 0.14 * sp;
    let hy = square * 0.42 * (1.0 - go * 0.75) - hips.x * ahead;
    b.q[0] = Quat::from_euler(EulerRot::YXZ, hy, -0.05 * ahead * run - 0.10 * duck + hips.y, -hips.z - 0.05 * side * run);
    b.p[0] = Vec3::new(0.0, hip_y, 0.02 + 0.05 * duck);
    if sit.is_some() {
        b.q[0] = turn * Quat::from_rotation_x(0.10);
        b.p[0] = turn * Vec3::new(0.0, 0.50, 0.04);
    }
    // binabagsakan ang bigat kapag patay na
    let pitch_up = i.pitch * (0.35 + 0.65 * aim) * live;
    // pagbato: pihit pakanan sa bwelo, pakaliwa pagbitaw
    let hurl = i.weapon.throwable();
    let (wind, toss) = if hurl { (smooth(i.wind) * live, i.toss.clamp(0.0, 1.0)) } else { (0.0, 1.0) };
    let fling = pulse(toss, 0.0, 0.30, 0.45, 1.0) * live;
    let square = square - 0.62 * wind + 0.75 * fling;
    let tw = |k: f32| Quat::from_rotation_y((square - hy) * k + tors.x * 0.55 * (1.0 - 0.7 * aim));
    let bend = -(0.10 + lean + 0.20 * duck) + breath + tors.y * 0.6 + 0.035 * i.kick + 0.16 * wind - 0.34 * fling;
    b.q[1] = Quat::from_rotation_y(hy) * tw(0.45) * Quat::from_rotation_x(bend * 0.45 + pitch_up * 0.22) * Quat::from_rotation_z(-0.05 * side * run + tors.z * 0.4);
    b.q[2] = Quat::from_rotation_y(hy) * tw(1.0) * Quat::from_rotation_x(bend + pitch_up * 0.48) * Quat::from_rotation_z(-0.06 * side * run + tors.z * 0.6);
    let nod = i.pitch * 0.92 * live - 0.06;
    let tilt = if long { -0.20 * aim } else { 0.0 };
    b.q[4] = Quat::from_euler(EulerRot::YXZ, -0.05 * aim, nod - 0.10 * aim, tilt);
    b.q[3] = b.q[2].slerp(b.q[4], 0.5) * Quat::from_rotation_x(-0.10 * aim);
    if let Some((_, _, t)) = sit {
        // pilipit ng gulugod mula upuan hanggang tingin
        b.q[1] = Quat::from_rotation_y(-t * 0.55) * b.q[1];
        b.q[2] = Quat::from_rotation_y(-t * 0.12) * b.q[2];
        // patayo ang ulo kahit nakahilig ang motor
        b.q[4] = Quat::from_rotation_z(-i.lean * 0.55) * b.q[4];
        b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    }
    for k in 1..5 {
        b.place(k);
    }

    // ---- baril ----
    let mk = marks(i.weapon);
    let eye = b.p[4] + b.q[4] * Vec3::new(0.0, 0.065, -0.085);
    // bulsa ng balikat kung saan nakasandal ang puwit ng baril
    let sho = |b: &Build, k: usize| b.p[2] + b.q[2] * (b.rest(SIDE[k] + ARM) - b.rest(2));
    let pocket = sho(&b, 0) + b.q[2] * Vec3::new(-0.055, 0.005, -0.075);
    let look = Quat::from_rotation_x(i.pitch * live);
    let bob = Vec3::new(i.phase.sin() * 0.014, (i.phase * 2.0).cos() * 0.014, 0.0) * go * (1.0 - 0.6 * aim);
    let mut gun = if i.weapon == WeaponId::Kal50 {
        // nakapatong sa poste ng tanke: ang pihitan ang hindi gumagalaw
        Transform { translation: PIHITAN - look * Vec3::new(0.0, -0.122, -0.173), rotation: look, scale: Vec3::ONE }
    } else if i.weapon == WeaponId::Drone {
        // controller sa harap ng tiyan, nakatagilid papunta sa mukha
        Transform { translation: b.p[2] + b.q[2] * Vec3::new(0.0, -0.20 + 0.006 * (i.time * 2.3).sin(), -0.29), rotation: b.q[2] * Quat::from_euler(EulerRot::YXZ, 0.05 * (i.time * 1.7).sin(), 0.62, 0.04 * (i.time * 2.9).sin()), scale: Vec3::ONE }
    } else if long {
        let up = {
            let q = look;
            // ang tubo ng rocket launcher ay nakapatong sa balikat, sa labas ng pisngi
            let x = if i.weapon == WeaponId::Rpg { 0.140 } else { 0.055 };
            let y = eye.y - (q * mk.sight).y - 0.012;
            let mut t = pocket - q * Vec3::new(0.0, -0.015, mk.butt);
            t.x = x;
            t.y = t.y * 0.25 + y * 0.75;
            (t, q)
        };
        let rdy = {
            let q = Quat::from_euler(EulerRot::YXZ, 0.42, -0.42 + i.pitch * 0.35, 0.10);
            (pocket + Vec3::new(-0.02, -0.075, 0.0) - q * Vec3::new(0.0, -0.015, mk.butt), q)
        };
        let rdy = if i.weapon == WeaponId::Rpg { (up.0 + Vec3::new(0.0, -0.02, 0.0), Quat::from_rotation_x(0.16 + i.pitch * 0.6)) } else { rdy };
        let port = {
            let s = (i.phase + 0.6).sin();
            let q = Quat::from_euler(EulerRot::YXZ, 0.95 + 0.10 * s, 0.62 + 0.05 * (i.phase * 2.0).sin(), 0.25);
            (b.p[2] + b.q[2] * Vec3::new(0.055 + 0.03 * s, 0.02, -0.255), q)
        };
        let (t, q) = (rdy.0.lerp(up.0, aim), rdy.1.slerp(up.1, aim));
        Transform { translation: t.lerp(port.0, sp), rotation: q.slerp(port.1, sp), scale: Vec3::ONE }
    } else if pistol {
        let out = (Vec3::new(0.012, eye.y - (look * mk.sight).y, 0.0) + look * Vec3::new(0.0, 0.0, -0.46) + Vec3::new(0.0, 0.0, eye.z + 0.10), look);
        let q = Quat::from_euler(EulerRot::YXZ, 0.12, -0.55 + i.pitch * 0.3, 0.0);
        let rdy = (b.p[2] + b.q[2] * Vec3::new(0.10, 0.02, -0.33), q);
        let s = i.phase.sin();
        let port = (b.p[2] + b.q[2] * Vec3::new(0.20 - 0.05 * s, -0.10 + 0.06 * s, -0.24 - 0.10 * s), Quat::from_rotation_x(-0.2 + 0.4 * s));
        let (t, q) = (rdy.0.lerp(out.0, aim), rdy.1.slerp(out.1, aim));
        Transform { translation: t.lerp(port.0, sp), rotation: q.slerp(port.1, sp), scale: Vec3::ONE }
    } else {
        let s = i.phase.sin() * go;
        let k = smooth(i.kick);
        let (t, q) = if i.weapon.melee() {
            (Vec3::new(0.22 - 0.24 * k, 0.02 + 0.16 * k + 0.05 * s, -0.30 - 0.16 * k - 0.10 * s), Quat::from_euler(EulerRot::YXZ, 0.25 + 1.0 * k, 0.85 - 1.5 * k, -0.2 - 0.6 * k))
        } else {
            // kamay: sa tabi -> likod ng ulo -> harap, pababa sa kabila
            let rest = Vec3::new(0.24, 0.06, -0.22 - 0.06 * s);
            let back = Vec3::new(0.34, 0.36, 0.14);
            let path = keys(toss, &[(0.0, back), (0.30, Vec3::new(0.12, 0.34, -0.52)), (0.60, Vec3::new(-0.10, -0.14, -0.40)), (1.0, rest)]);
            let p = if toss < 1.0 { path } else { rest.lerp(back, wind) };
            (p, Quat::from_rotation_x(0.2 + 0.9 * wind - 1.3 * fling))
        };
        Transform { translation: b.p[2] + Quat::from_rotation_y(-0.1) * look * t, rotation: look * q, scale: Vec3::ONE }
    };
    gun.translation += bob + gun.rotation * Vec3::new(0.0, 0.004, 0.045) * i.kick * (long || pistol) as i32 as f32;
    let mut mag = Vec3::ZERO;
    let rl = if i.reload >= 0.0 { pulse(i.reload, 0.0, 0.14, 0.82, 1.0) } else { 0.0 };
    if rl > 0.0 {
        gun.rotation *= Quat::from_euler(EulerRot::YXZ, 0.18 * rl, 0.28 * rl, -0.45 * rl);
        gun.translation += Vec3::new(-0.02, -0.05, 0.02) * rl;
    }
    if i.heal {
        // ibinaba ang baril habang nagbebenda
        let q = Quat::from_euler(EulerRot::YXZ, 0.7, -0.95, 0.4);
        gun = Transform { translation: b.p[2] + b.q[2] * Vec3::new(0.10, -0.16, -0.24), rotation: q, scale: Vec3::ONE };
    }

    // ---- kamay ----
    let free_l = {
        let s = i.phase.sin();
        let q = b.q[2] * Quat::from_rotation_x(0.55 + 0.35 * s * go + 0.35 * duck);
        let a = sho(&b, 1);
        // nakababa sa tabi, umiindayog habang lumalakad
        let w = a + b.q[2] * Vec3::new(-0.10, -0.42 + 0.10 * (s * go).max(0.0), -0.16 - 0.16 * s * go - 0.05 * jog);
        // nakaturo sa pagbabatuhan habang bumubwelo
        let k = wind.max(1.0 - smooth(toss * 3.5));
        let w = w.lerp(a + look * Vec3::new(0.0, 0.10, -0.50), k);
        let q = q.slerp(look * Quat::from_euler(EulerRot::YXZ, -0.1, 1.45, 0.2), k);
        (w, q)
    };
    let r = hold.r;
    let rw = r.map(|g| (gun.transform_point(g.p), gun.rotation * g.q, g.f)).unwrap_or((sho(&b, 0) - Vec3::Y * 0.45, b.q[2], loose(rifle, 0)));
    let lw = if i.heal {
        let t = i.time * 5.0;
        (rw.0 + b.q[2] * Vec3::new(0.02 + 0.045 * t.sin(), 0.075 + 0.03 * t.cos(), 0.05), b.q[2] * Quat::from_euler(EulerRot::YXZ, -0.7, 0.35, 0.5), loose(rifle, 1))
    } else {
        match (hold.l, hold.m) {
            (Some(g), m) => {
                let base = (gun.transform_point(g.p), gun.rotation * g.q, g.f);
                if rl > 0.0 {
                    let x = i.reload;
                    let to = pulse(x, 0.05, 0.16, 0.74, 0.88);
                    let out = pulse(x, 0.20, 0.38, 0.46, 0.62);
                    mag = Vec3::new(-0.05, -0.24, 0.06) * out;
                    let g2 = m.unwrap_or(Grip { p: g.p.lerp(r.map_or(g.p, |r| r.p), 0.5) + Vec3::new(-0.02, 0.0, 0.0), ..g });
                    let near = (gun.transform_point(g2.p + mag), gun.rotation * g2.q, g2.f);
                    (base.0.lerp(near.0, to), base.1.slerp(near.1, to), std::array::from_fn(|k| base.2[k].slerp(near.2[k], to)))
                } else {
                    base
                }
            }
            _ => (free_l.0, free_l.1, loose(rifle, 1)),
        }
    };
    if hurl && toss < 0.72 {
        // wala na sa kamay
        gun.scale = Vec3::splat(0.0001);
    }
    let mut hands = [rw, lw];
    // nakatayo ang mortar sa harap: isang kamay sa bunganga ng tubo, isa sa paa nito
    let crew = i.weapon == WeaponId::Mortar && live > 0.0 && i.ride.is_none() && !i.heal && i.prone < 0.1;
    if crew && i.aim > 0.0 {
        let k = smooth(i.aim * 2.0);
        let drop = i.kick * 0.05;
        let (r, l) = (Vec3::new(0.10, 0.99 + drop, -0.50), Vec3::new(-0.14, 0.72, -0.50));
        hands[0] = (hands[0].0.lerp(r, k), hands[0].1.slerp(b.q[2] * Quat::from_euler(EulerRot::YXZ, 0.5, 0.9, 0.7), k), std::array::from_fn(|n| hands[0].2[n].slerp(loose(rifle, 0)[n], k)));
        hands[1] = (hands[1].0.lerp(l, k), hands[1].1.slerp(b.q[2] * Quat::from_euler(EulerRot::YXZ, -0.4, 0.8, -0.6), k), std::array::from_fn(|n| hands[1].2[n].slerp(loose(rifle, 1)[n], k)));
        gun.scale = Vec3::splat((1.0 - k).max(0.0001));
    }
    if let Some((seat, _, kind)) = hang {
        // kaliwang kamay sa tubo sa tabi ng pinto; binibitawan kapag tumututok o bumabaril
        let m = if seat == HANG { -1.0 } else { 1.0 };
        let bar = if kind > 0.5 { Vec3::new(0.12 * m, 1.14, -0.30) } else { Vec3::new(0.18 * m, 1.05, -0.28) };
        let free = smooth(i.aim.max((i.kick * 4.0).min(1.0)).max(if rl > 0.0 { 1.0 } else { 0.0 }));
        let g = rail_grip();
        let (p, q) = (turn * bar + turn * (g.p - Vec3::new(0.0, -0.056, -0.118)), turn * g.q);
        let l = hands[1];
        hands[1] = (p.lerp(l.0, free), q.slerp(l.1, free), std::array::from_fn(|k| g.f[k].slerp(l.2[k], free)));
    }
    // kapag hindi abot ng braso, ilapit ang baril sa halip na maiwan ang kamay
    if hold.l.is_some() && !i.heal && live > 0.0 && hang.is_none() && !(crew && i.aim > 0.3) {
        for _ in 0..3 {
            for k in 0..2 {
                let s = SIDE[k];
                let a = sho(&b, k) + b.q[2] * Vec3::new(0.0, 0.0, -0.03);
                let max = (b.len(s + ARM, s + FORE) + b.len(s + FORE, s + HAND)) * 0.985;
                let v = hands[k].0 - a;
                let over = v.length() - max;
                if over > 0.0 {
                    let m = -v.normalize() * over;
                    gun.translation += m;
                    hands[0].0 += m;
                    hands[1].0 += m;
                }
            }
        }
    }
    let poles = if long {
        [Vec3::new(0.75, -1.0, 0.35).lerp(Vec3::new(1.0, -0.75, 0.3), aim), Vec3::new(-0.45, -1.0, 0.10)]
    } else if pistol {
        [Vec3::new(0.8, -1.0, 0.2), Vec3::new(-0.8, -1.0, 0.2)]
    } else {
        [Vec3::new(0.55, -0.9, 0.7), Vec3::new(-0.6, -0.5, 1.0)]
    };

    if d > 0.0 {
        let hands = [(hands[0].0, hands[0].1, hands[0].2), (hands[1].0, hands[1].1, hands[1].2)];
        return tumble(b, rest, i, d, feet, hands, gun, rifle, ground);
    }
    let two = hold.l.is_some() && !i.heal;
    b.arm(0, hands[0].0, hands[0].1, &hands[0].2, poles[0], Vec3::new(0.0, 0.10 * aim, 0.10));
    b.arm(1, hands[1].0, hands[1].1, &hands[1].2, poles[1], Vec3::new(0.0, 0.04 * aim, if two { 0.30 } else { 0.0 }));
    for k in 0..2 {
        let (foot, q, toe) = feet[k];
        let m = if k == 0 { 1.0 } else { -1.0 };
        let mut pole = if sit.is_some() { turn * Vec3::new(0.25 * m, 0.6, -1.0) } else { q * Vec3::new(0.10 * m, 0.0, -1.0) };
        if k == 0 {
            pole += Vec3::new(0.35, -0.25, 0.0) * duck * (1.0 - go);
        }
        b.leg(k, foot, q, toe, pole);
    }
    (b.done(), gun, mag)
}

/// Kaliwang kamay na nakahawak sa patayong tubo (galing sa kapit sa harapan ng SM-9).
fn rail_grip() -> Grip {
    static G: std::sync::OnceLock<Grip> = std::sync::OnceLock::new();
    *G.get_or_init(|| Grips::default().get(false, WeaponId::Sm9).l.expect("kapit ng sm9"))
}

/// Halo ng dalawang tindig.
fn blend(a: (Joints, Transform, Vec3), b: (Joints, Transform, Vec3), k: f32) -> (Joints, Transform, Vec3) {
    let gun = Transform { translation: a.1.translation.lerp(b.1.translation, k), rotation: a.1.rotation.slerp(b.1.rotation, k), scale: a.1.scale.lerp(b.1.scale, k) };
    (std::array::from_fn(|n| (a.0[n].0.lerp(b.0[n].0, k), a.0[n].1.slerp(b.0[n].1, k))), gun, a.2.lerp(b.2, k))
}

/// Nakadown: nakasalampak nang patagilid, nakasandal sa isang kamay, hawak ng kabila ang sugat; nakatayo ang isang tuhod,
/// nakatiklop sa lupa ang isa. Kapag gumagalaw: umaabot ang kamay, tumutulak ang paa, at kinakaladkad ang balakang.
fn salampak(rest: &Rest, rifle: &Hold, i: &PoseIn, ground: &dyn Fn(f32, f32) -> f32) -> (Joints, Transform, Vec3) {
    const HAKBANG: f32 = 0.58;
    let mut b = Build::new(rest);
    let speed = (i.fwd * i.fwd + i.side * i.side).sqrt();
    let go = smooth(speed / 0.45);
    let dir = if speed > 0.05 { Vec3::new(i.side, 0.0, -i.fwd) / speed } else { Vec3::NEG_Z };
    let ph = i.phase / std::f32::consts::TAU * stride(speed, 0.86) / HAKBANG;
    let g = |v: Vec3| ground(v.x, v.z).clamp(-0.35, 0.35);
    // 0.62 ng siklo ay nakatukod at naiiwan sa lupa, ang natitira ay nakaangat papunta sa unahan
    let step = |off: f32| {
        const D: f32 = 0.62;
        let u = (ph + off).rem_euclid(1.0);
        let half = HAKBANG * D * 0.5;
        if u < D { (half - u / D * half * 2.0, 0.0) } else { let v = (u - D) / (1.0 - D); (-half + smooth(v) * half * 2.0, (v * std::f32::consts::PI).sin()) }
    };
    let t = i.time;
    let pant = (t * 2.3).sin();
    let heave = (ph * std::f32::consts::TAU + 0.8).sin() * go;
    // ang mga binti ay nakaturo sa kaliwa ng tinitingnan
    const PIHIT: f32 = 1.72;
    let at = |a: f32| Quat::from_rotation_y(PIHIT + a);
    let base = at(0.0);
    let hip = base * Vec3::new(0.02, 0.0, -0.06);
    b.p[0] = hip + Vec3::Y * (g(hip) + 0.092 + 0.030 * heave.max(0.0));
    b.q[0] = base * Quat::from_rotation_z(-0.24) * Quat::from_rotation_x(0.64 + 0.05 * heave);
    b.q[1] = at(-0.18) * Quat::from_rotation_z(-0.24) * Quat::from_rotation_x(0.56 + 0.02 * pant + 0.06 * heave);
    b.q[2] = at(-0.52) * Quat::from_rotation_z(-0.12) * Quat::from_rotation_x(0.30 + 0.03 * pant + 0.05 * heave);
    // nakatingin sa tinititigan, lumalaylay paminsan-minsan
    let droop = -0.16 - 0.16 * (t * 0.6).sin().max(0.0) + 0.03 * pant + i.pitch.clamp(-0.5, 0.6) * 0.55;
    b.q[4] = Quat::from_euler(EulerRot::YXZ, 0.30 + 0.06 * (t * 0.5).sin(), droop, -0.10);
    b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    for k in 1..5 {
        b.place(k);
    }
    let sho = |b: &Build, k: usize| b.p[2] + b.q[2] * (b.rest(SIDE[k] + ARM) - b.rest(2));
    // kanang kamay: nakatukod sa lupa sa likod ng balikat
    let s0 = sho(&b, 0);
    let out = (base * Vec3::new(0.62, 0.0, 0.78)).normalize();
    let (s, up) = step(0.0);
    let mut w = (s0 + out * 0.17 + dir * s * go).with_y(0.0);
    w.y = g(w) + 0.065 + 0.09 * up * go;
    let q = Quat::from_euler(EulerRot::YXZ, (-out.x).atan2(-out.z) - 0.35, -1.34 + 0.5 * up * go, 0.0);
    let f = loose(rifle, 0).map(|q| Quat::IDENTITY.slerp(q, 0.25 + 0.4 * up * go));
    b.arm(0, w, q, &f, out + Vec3::Y * 0.25, Vec3::new(0.0, 0.06, 0.0));
    // kaliwang kamay: nakadiin sa sugat sa tiyan
    let w = b.p[1] + b.q[1] * Vec3::new(0.035, 0.035, -0.165 + 0.004 * pant);
    let q = b.q[1] * Quat::from_euler(EulerRot::YXZ, -1.25, 0.15, 0.10);
    b.arm(1, w, q, &loose(rifle, 1), b.q[1] * Vec3::new(-1.0, -0.45, -0.15), Vec3::ZERO);
    // kaliwang binti: nakatayo ang tuhod, tumutulak ang paa
    let (s, up) = step(0.5);
    let mut foot = hip + base * Vec3::new(-0.15, 0.0, -0.47) + dir * s * 0.75 * go;
    foot.y = g(foot) + b.rest(SIDE[1] + FOOT).y + 0.07 * up * go;
    b.leg(1, foot, base * Quat::from_rotation_y(0.22), 0.0, base * Vec3::new(-0.30, 1.0, -0.25));
    // kanang binti: nakatiklop at nakahiga sa lupa
    let mut foot = hip + base * Vec3::new(0.0, 0.0, -0.45) + dir * s * 0.25 * go;
    foot.y = g(foot) + 0.075;
    b.leg(0, foot, base * Quat::from_rotation_y(-0.25) * Quat::from_rotation_z(-1.42), 0.0, base * Vec3::new(1.0, 0.16, -0.25));
    // nakasukbit sa likod ang baril: hindi iginuguhit
    (b.done(), Transform::from_xyz(0.0, 0.4, 0.2).with_scale(Vec3::splat(0.0001)), Vec3::ZERO)
}

/// Nakadapa: ang ugat ay nasa ilalim ng ulo, ang katawan ay nasa likod nito. Gumagapang kapag gumagalaw.
fn lying(rest: &Rest, hold: &Hold, rifle: &Hold, i: &PoseIn, ground: &dyn Fn(f32, f32) -> f32) -> (Joints, Transform, Vec3) {
    if i.down {
        return salampak(rest, rifle, i, ground);
    }
    let mut b = Build::new(rest);
    let speed = (i.fwd * i.fwd + i.side * i.side).sqrt();
    let go = (speed / 0.8).min(1.0) * if i.dead > 0.0 { 0.0 } else { 1.0 };
    let limp = smooth(i.dead * 1.6);
    let ph = i.phase * 0.9 * if i.fwd < -0.1 { -1.0 } else { 1.0 };
    let (s, c) = ph.sin_cos();
    // hilig ng lupa mula ulo hanggang paa
    let slope = Quat::from_rotation_x(-((ground(0.0, 1.35) - ground(0.0, 0.0)) / 1.35).atan());
    let long = is_long(i.weapon);
    let wig = Quat::from_rotation_z(0.10 * s * go) * Quat::from_rotation_y(0.10 * c * go);
    let up = 1.0 - limp;
    b.q[0] = slope * wig * Quat::from_rotation_x(-1.53);
    b.q[1] = slope * wig * Quat::from_rotation_x(-1.53 + 0.17 * up);
    b.q[2] = slope * Quat::from_rotation_y(-0.10 * up * long as i32 as f32) * Quat::from_rotation_x(-1.53 + (0.40 + i.pitch.max(0.0) * 0.3) * up);
    b.q[4] = Quat::from_euler(EulerRot::YXZ, 0.9 * limp, i.pitch * 0.85 * up - 0.10 - 1.2 * limp, if long { -0.10 * up } else { 0.0 });
    b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    b.p[0] = Vec3::new(0.0, 0.105, 0.0);
    for k in 1..5 {
        b.place(k);
    }
    // ilagay ang ulo sa ibabaw ng ugat
    let base = slope * Vec3::new(0.0, 0.105, -b.p[4].z - 0.03 - 0.02 * c * go);
    b.p[0] = base;
    for k in 1..5 {
        b.place(k);
    }
    let mk = marks(i.weapon);
    let eye = b.p[4] + b.q[4] * Vec3::new(0.0, 0.065, -0.085);
    let sho = |b: &Build, k: usize| b.p[2] + b.q[2] * (b.rest(SIDE[k] + ARM) - b.rest(2));
    let look = Quat::from_rotation_x(i.pitch * up);
    let mut gun = if long {
        let mut t = sho(&b, 0) + Vec3::new(-0.05, 0.0, -0.05) - look * Vec3::new(0.0, -0.015, mk.butt);
        t.x = 0.055;
        t.y = t.y.max(eye.y - (look * mk.sight).y - 0.03).max(0.10);
        // ang baril ay nakapihit sa ibabaw ng braso habang gumagapang
        let q = look.slerp(Quat::from_euler(EulerRot::YXZ, 0.85, 0.05, 0.9), go * 0.8);
        Transform { translation: t + Vec3::new(-0.02, -0.05, -0.05 * s) * go, rotation: q, scale: Vec3::ONE }
    } else {
        Transform { translation: Vec3::new(0.02, eye.y - (look * mk.sight).y - 0.02, eye.z) + look * Vec3::new(0.0, 0.0, -0.42), rotation: look, scale: Vec3::ONE }
    };
    gun.translation += gun.rotation * Vec3::new(0.0, 0.004, 0.035) * i.kick;
    let mut mag = Vec3::ZERO;
    let rl = if i.reload >= 0.0 { pulse(i.reload, 0.0, 0.14, 0.82, 1.0) } else { 0.0 };
    gun.rotation *= Quat::from_euler(EulerRot::YXZ, 0.10 * rl, 0.10 * rl, -0.7 * rl);
    if limp > 0.0 {
        gun = Transform { translation: gun.translation.lerp(Vec3::new(0.25, 0.04, -0.45), limp), rotation: gun.rotation.slerp(Quat::from_euler(EulerRot::YXZ, 0.6, 0.0, 1.5), limp), scale: Vec3::ONE };
    }
    let at = |k: usize| {
        let m = if k == 0 { 1.0 } else { -1.0 };
        (sho(&b, k) + Vec3::new(0.10 * m, 0.0, -0.34 - 0.16 * m * s * go), slope * Quat::from_euler(EulerRot::YXZ, 0.35 * m, -1.45, 0.0), loose(rifle, k))
    };
    let mut hands = [at(0), at(1)];
    for h in &mut hands {
        h.0.y = ground(h.0.x, h.0.z).clamp(-0.3, 0.3) + 0.05;
    }
    if limp < 0.5 && !i.heal {
        if let Some(g) = hold.r {
            hands[0] = (gun.transform_point(g.p), gun.rotation * g.q, g.f);
        }
        if let Some(g) = hold.l {
            let h = (gun.transform_point(g.p), gun.rotation * g.q, g.f);
            let to = if rl > 0.0 { pulse(i.reload, 0.05, 0.16, 0.74, 0.88) } else { 0.0 };
            mag = Vec3::new(-0.04, -0.12, 0.04) * if rl > 0.0 { pulse(i.reload, 0.20, 0.38, 0.46, 0.62) } else { 0.0 };
            let g2 = hold.m.unwrap_or(g);
            hands[1] = (h.0.lerp(gun.transform_point(g2.p + mag), to), h.1.slerp(gun.rotation * g2.q, to), std::array::from_fn(|k| h.2[k].slerp(g2.f[k], to)));
        }
        for _ in 0..3 {
            for k in 0..2 {
                let s = SIDE[k];
                let a = sho(&b, k);
                let v = hands[k].0 - a;
                let over = v.length() - (b.len(s + ARM, s + FORE) + b.len(s + FORE, s + HAND)) * 0.985;
                if over > 0.0 && (k == 0 || hold.l.is_some()) {
                    let m = -v.normalize() * over;
                    gun.translation += m;
                    hands[0].0 += m;
                    hands[1].0 += m;
                }
            }
        }
    }
    for k in 0..2 {
        let m = if k == 0 { 1.0 } else { -1.0 };
        b.arm(k, hands[k].0, hands[k].1, &hands[k].2, Vec3::new(1.0 * m, -0.55, 0.15), Vec3::new(0.0, 0.12, 0.10));
        // binti: nakabuka, nakahatak ang isa habang gumagapang
        let pull = (0.5 + 0.5 * s * m) * go;
        let l = Vec3::new(m * (0.17 + 0.16 * pull), -0.86 + 0.34 * pull, 0.0);
        let mut t = b.p[0] + slope * wig * Quat::from_rotation_x(-1.5708) * l;
        t.y = ground(t.x, t.z).clamp(-0.45, 0.45) + 0.075;
        let q = slope * Quat::from_rotation_x(-1.5708) * Quat::from_euler(EulerRot::YXZ, -0.75 * m, -0.80, 0.0);
        b.leg(k, t, q, 0.15, slope * Vec3::new(m, -0.35, -0.2));
    }
    (b.done(), gun, mag)
}

/// Tumatawid: nakatukod ang kaliwang kamay, nakatiklop ang mga binti sa gilid.
/// Halo ng mga posisyon sa takdang oras: (oras, halaga).
fn keys(t: f32, k: &[(f32, Vec3)]) -> Vec3 {
    let n = k.iter().position(|x| x.0 > t).unwrap_or(k.len());
    if n == 0 || n == k.len() {
        return k[n.min(k.len() - 1)].1;
    }
    let (a, b) = (k[n - 1], k[n]);
    a.1.lerp(b.1, smooth((t - a.0) / (b.0 - a.0)))
}
/// Pag-akyat at paglusot: kapit sa gilid, hatak, sampa ng isang paa, lusot, at lapag.
fn over(rest: &Rest, hold: &Hold, rifle: &Hold, i: &PoseIn) -> (Joints, Transform, Vec3) {
    let _ = hold;
    let t = i.climb;
    let mut b = Build::new(rest);
    // x = yuko, y = lingon, z = tagilid
    let v = Vec3::new;
    let bow = keys(t, &[(0.0, v(-0.06, 0.0, 0.0)), (0.25, v(-0.12, 0.05, 0.0)), (0.52, v(-0.88, 0.30, -0.28)), (0.76, v(-0.70, 0.12, -0.14)), (1.0, v(-0.22, 0.0, 0.0))]);
    b.p[0] = keys(t, &[(0.0, v(0.0, 0.90, 0.06)), (0.25, v(0.0, 0.86, 0.12)), (0.52, v(0.06, 0.42, 0.16)), (0.76, v(0.03, 0.50, 0.14)), (1.0, v(0.0, 0.72, 0.05))]);
    let turn = |k: f32| Quat::from_euler(EulerRot::YXZ, bow.y * k, bow.x * (1.0 + 0.12 * (1.0 - k)), bow.z * k);
    b.q[0] = turn(1.0);
    b.q[1] = turn(0.8);
    b.q[2] = turn(0.5);
    b.q[4] = Quat::from_rotation_x(-0.12 + i.pitch * 0.3 + 0.25 * pulse(t, 0.0, 0.1, 0.25, 0.45));
    b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    for k in 1..5 {
        b.place(k);
    }
    for k in 0..2 {
        let m = if k == 0 { 1.0 } else { -1.0 };
        let a = b.p[2] + b.q[2] * (b.rest(SIDE[k] + ARM) - b.rest(2));
        // hawak sa gilid hanggang makalampas ang balakang; huling bibitaw ang kaliwa
        let off = if k == 0 { (0.56, 0.74) } else { (0.70, 0.90) };
        let hold = smooth(t / 0.10) * (1.0 - smooth((t - off.0) / (off.1 - off.0)));
        let free = a + b.q[2] * Vec3::new(0.14 * m, -0.34, -0.24);
        let w = free.lerp(i.ledge + Vec3::new(0.21 * m, 0.045, 0.02), hold);
        let flat = Quat::from_euler(EulerRot::YXZ, 0.30 * m, -1.30, 0.0);
        let q = (b.q[2] * Quat::from_rotation_x(0.6)).slerp(flat, hold);
        let f = loose(rifle, k).map(|q| Quat::IDENTITY.slerp(q, 1.0 - 0.6 * hold));
        b.arm(k, w, q, &f, Vec3::new(0.9 * m, -0.5, 0.6), Vec3::new(0.0, 0.14 * hold, 0.12 * hold));
    }
    let y = b.rest(SIDE[0] + FOOT).y;
    let r = keys(t, &[(0.0, v(0.11, y, 0.0)), (0.22, v(0.13, y + 0.30, -0.02)), (0.50, v(0.30, y + 0.10, -0.26)), (0.76, v(0.16, y + 0.02, -0.30)), (1.0, v(0.13, y, -0.12))]);
    let l = keys(t, &[(0.0, v(-0.11, y, 0.06)), (0.25, v(-0.12, y + 0.04, 0.16)), (0.52, v(-0.16, y + 0.10, 0.50)), (0.76, v(-0.16, y + 0.22, 0.16)), (1.0, v(-0.12, y, 0.16))]);
    let point = pulse(t, 0.05, 0.3, 0.7, 0.98);
    b.leg(0, r, Quat::from_rotation_x(-0.45 * point), 0.1, Vec3::new(0.45, 0.35, -1.0));
    b.leg(1, l, Quat::from_rotation_x(-1.05 * point), 0.2 * point, Vec3::new(-0.40, -0.1, -1.0));
    // nakasukbit sa likod ang baril
    let gun = Transform { translation: b.p[2] + b.q[2] * Vec3::new(0.03, 0.10, 0.19), rotation: b.q[2] * Quat::from_euler(EulerRot::YXZ, 1.5708, -0.95, 0.0), scale: Vec3::ONE };
    (b.done(), gun, Vec3::ZERO)
}
fn driving(rest: &Rest, rifle: &Hold, i: &PoseIn) -> (Joints, Transform, Vec3) {
    let mut b = Build::new(rest);
    let jeep = matches!(i.ride, Some((Ride::Jeep, ..)));
    let motor = matches!(i.ride, Some((Ride::Motor, ..)));
    let scoot = matches!(i.ride, Some((Ride::Scoot, ..)));
    let ebike = matches!(i.ride, Some((Ride::Ebike, ..)));
    let wheel = jeep || ebike;
    let st = i.side.clamp(-0.65, 0.65);
    let hum = (i.time * 23.0).sin() * 0.0015;
    b.p[0] = Vec3::new(0.0, 0.50 + hum, 0.03);
    let lean = if jeep { 0.10 } else if motor { -0.30 } else if scoot { -0.16 } else if ebike { 0.06 } else { -0.10 };
    b.q[0] = Quat::from_rotation_x(lean);
    b.q[1] = Quat::from_rotation_z(-0.08 * st) * Quat::from_rotation_x(lean * 0.3 - 0.06);
    b.q[2] = Quat::from_rotation_z(-0.14 * st) * Quat::from_rotation_x(-0.12);
    b.q[4] = Quat::from_rotation_z(-i.lean * 0.62) * Quat::from_euler(EulerRot::YXZ, st * 0.5, -0.04, 0.0);
    b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    for k in 1..5 {
        b.place(k);
    }
    for k in 0..2 {
        let m = if k == 0 { 1.0 } else { -1.0 };
        let (w, q) = if wheel {
            // manibela: nakahilig na bilog, sa alas-tres at alas-nuwebe
            let (c, slant, r) = if jeep { (Vec3::new(0.0, 0.68, -0.42), -0.55, 0.185) } else { (Vec3::new(0.0, 0.64, -0.33), -0.82, 0.165) };
            let tilt = Quat::from_rotation_x(slant);
            let a = st * 1.6;
            let on = tilt * Quat::from_rotation_z(a) * Vec3::new(r * m, 0.03, 0.0);
            (c + on + Vec3::new(0.0, -0.01, 0.075), tilt * Quat::from_rotation_z(a) * Quat::from_rotation_z(0.75 * m) * Quat::from_rotation_x(1.75))
        } else {
            let turn = Quat::from_rotation_y(if motor || scoot { st * 0.3 } else { st });
            let (grip, stem) = if motor { (Vec3::new(0.300 * m, 0.0, 0.085), Vec3::new(0.0, 0.655, -0.60)) } else if scoot { (Vec3::new(0.295 * m, 0.0, 0.085), Vec3::new(0.0, 0.680, -0.640)) } else { (Vec3::new(0.345 * m, 0.0, 0.085), Vec3::new(0.0, 0.612, -0.59)) };
            (turn * grip + stem, turn * Quat::from_rotation_z(1.35 * m) * Quat::from_rotation_x(1.35))
        };
        b.arm(k, w, q, &loose(rifle, k).map(|q| Quat::IDENTITY.slerp(q, 1.7)), Vec3::new(0.7 * m, -0.9, 0.2), Vec3::new(0.0, 0.0, 0.15));
        let foot = b.rest(SIDE[k] + FOOT).y;
        let (p, fq) = if motor { (Vec3::new(0.205 * m, foot - 0.095, -0.12), Quat::from_rotation_y(-0.10 * m)) } else if scoot { (Vec3::new(0.105 * m, foot + 0.018, -0.34 - 0.03 * m), Quat::from_rotation_x(0.06)) } else if ebike { (Vec3::new(0.10 * m, foot - 0.030, -0.44 - 0.03 * m), Quat::from_rotation_x(0.22)) } else if jeep { (Vec3::new(0.13 * m, foot + 0.09, -0.50 - 0.03 * m), Quat::from_rotation_x(0.35)) } else { (Vec3::new(0.19 * m, foot - 0.16, -0.18), Quat::from_rotation_y(-0.15 * m)) };
        b.leg(k, p, fq, 0.0, Vec3::new(if wheel { 0.25 } else if motor || scoot { 0.12 } else { 0.35 } * m, 0.5, -1.0));
    }
    // nakatago ang baril habang nagmamaneho
    (b.done(), Transform::from_xyz(0.0, 0.4, 0.0).with_scale(Vec3::splat(0.0001)), Vec3::ZERO)
}

/// Pagtumba: bumibigay ang tuhod, saka bumabagsak ang katawan nang paharap, patalikod o patagilid.
fn tumble(mut b: Build, rest: &Rest, i: &PoseIn, d: f32, feet: [(Vec3, Quat, f32); 2], hands: [(Vec3, Quat, [Quat; 15]); 2], gun: Transform, rifle: &Hold, ground: &dyn Fn(f32, f32) -> f32) -> (Joints, Transform, Vec3) {
    let a = smooth(d / 0.5);
    let f = smooth((d - 0.18) / 0.82);
    let f = f * f * (2.0 - f);
    // ikot ng katawan at pwesto ng balakang kapag nakahiga na
    let (lie, hip, turn) = match i.way % 3 {
        0 => (Quat::from_euler(EulerRot::YXZ, 0.25, 1.50, 0.0), Vec3::new(0.05, 0.115, 0.42), 0.75),
        1 => (Quat::from_euler(EulerRot::YXZ, -0.35, -1.52, 0.0), Vec3::new(0.0, 0.125, -0.30), -0.9),
        _ => (Quat::from_euler(EulerRot::YXZ, 0.5, 0.35, 1.42), Vec3::new(-0.35, 0.165, 0.10), 0.2),
    };
    let face_down = i.way % 3 == 1;
    let at = |v: Vec3| v + Vec3::Y * ground(v.x, v.z).clamp(-0.4, 0.4);
    let old = (b.p[0], b.q[0], b.q[1], b.q[2], b.q[4]);
    let knee = Vec3::new(old.0.x, old.0.y - 0.42 * a, old.0.z - 0.04 * a);
    b.p[0] = knee.lerp(at(hip), f);
    b.q[0] = (old.1 * Quat::from_rotation_x(-0.25 * a)).slerp(lie, f);
    let slump = Quat::from_rotation_x(-0.5 * a * (1.0 - f));
    b.q[1] = (old.2 * slump).slerp(lie * Quat::from_rotation_z(0.10), f);
    b.q[2] = (old.3 * slump * slump).slerp(lie * Quat::from_rotation_z(0.16), f);
    b.q[4] = (old.4 * slump * slump).slerp(lie * Quat::from_euler(EulerRot::YXZ, turn, -0.10, 0.12), f);
    b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    for k in 1..5 {
        b.place(k);
    }
    let relax = [loose(rifle, 0), loose(rifle, 1)];
    for k in 0..2 {
        let m = if k == 0 { 1.0 } else { -1.0 };
        let s = b.p[2] + b.q[2] * (b.rest(SIDE[k] + ARM) - b.rest(2));
        // braso: nakalapag sa lupa sa magkabilang gilid
        let reach = lie * match (i.way % 3, k) {
            (0, 0) => Vec3::new(0.40, 0.06, -0.10),
            (0, _) => Vec3::new(-0.30, -0.36, -0.10),
            (1, 0) => Vec3::new(0.30, 0.30, 0.0),
            (1, _) => Vec3::new(-0.38, -0.12, 0.0),
            (_, 0) => Vec3::new(0.05, 0.10, -0.42),
            _ => Vec3::new(-0.05, -0.10, -0.40),
        };
        let mut w = s + reach;
        w.y = at(w).y - w.y + 0.045;
        let hq = lie * Quat::from_euler(EulerRot::YXZ, 0.0, if face_down { -0.1 } else { 0.2 }, 0.5 * m);
        let (hw, h0) = (hands[k].0 - Vec3::Y * 0.42 * a * (1.0 - f), hands[k].1);
        let drop = smooth(d * 1.6);
        let fing: [Quat; 15] = std::array::from_fn(|n| hands[k].2[n].slerp(relax[k][n], drop));
        let pole = Vec3::new(0.7 * m, -0.4, 0.2).lerp(lie * Vec3::new(m, -0.5, 0.0) + Vec3::Y * 0.35, f);
        b.arm(k, hw.lerp(w, smooth(d * 1.25)), h0.slerp(hq, smooth(d * 1.4)), &fing, pole, Vec3::ZERO);
        // binti
        let (foot, fq, _) = feet[k];
        let l = match (i.way % 3, k) {
            (0, 0) => Vec3::new(0.24, -0.82, -0.02),
            (0, _) => Vec3::new(-0.20, -0.62, -0.02),
            (1, 0) => Vec3::new(0.16, -0.84, 0.0),
            (1, _) => Vec3::new(-0.30, -0.66, 0.0),
            (_, 0) => Vec3::new(0.02, -0.66, -0.30),
            _ => Vec3::new(-0.05, -0.80, -0.06),
        };
        let mut t = b.p[0] + lie * l;
        t.y = at(t).y - t.y + 0.075;
        let pole = (Vec3::NEG_Z).lerp(lie * Vec3::new(0.55 * m, 0.0, -1.0) + Vec3::Y * 0.2, f);
        let lq = lie * Quat::from_euler(EulerRot::YXZ, -0.7 * m, -0.75, 0.0);
        b.leg(k, foot.lerp(t, f), fq.slerp(lq, f), 0.1, pole);
    }
    // nabitawan ang baril
    let g = smooth(d * 1.35);
    let at_g = at(Vec3::new(0.62, 0.0, hip.z * 0.4 - 0.12));
    let gun = Transform { translation: gun.translation.lerp(at_g + Vec3::Y * 0.035, g), rotation: gun.rotation.slerp(Quat::from_euler(EulerRot::YXZ, 0.9, 0.0, 1.5), g), scale: Vec3::ONE };
    let _ = rest;
    (b.done(), gun, Vec3::ZERO)
}

/// Pagbagsak, parachute at paglangoy.
fn airborne(rest: &Rest, rifle: &Hold, i: &PoseIn) -> (Joints, Transform, Vec3) {
    let mut b = Build::new(rest);
    let t = i.time;
    let shake = Vec3::new((t * 9.0).sin() * 0.012, (t * 11.3).cos() * 0.014, (t * 7.7).sin() * 0.01);
    let (body, hip, arms, legs, head): (Quat, Vec3, [Vec3; 2], [Vec3; 2], f32) = match i.act {
        Act::Fall => {
            let dive = (-i.pitch / 1.2).clamp(0.0, 1.0);
            let q = Quat::from_rotation_z(-0.18 * i.side.clamp(-1.0, 1.0)) * Quat::from_rotation_x(-1.22 - 0.75 * dive);
            let sp = 1.0 - 0.75 * dive;
            (q, Vec3::Y * 1.0, [Vec3::new(0.16 + 0.28 * sp, 0.18 * sp - 0.36 * dive, 0.10), Vec3::new(-0.16 - 0.28 * sp, 0.18 * sp - 0.36 * dive, 0.10)], [Vec3::new(0.14 + 0.16 * sp, -0.72, 0.26), Vec3::new(-0.14 - 0.16 * sp, -0.70, 0.30)], 0.85 - 0.4 * dive)
        }
        Act::Chute => {
            let w = (t * 1.3).sin() * 0.04;
            (Quat::from_rotation_z(w - 0.16 * i.side.clamp(-1.0, 1.0)) * Quat::from_rotation_x(0.10), Vec3::Y * 0.98, [Vec3::new(0.035, 0.40, -0.10), Vec3::new(-0.035, 0.40, -0.10)], [Vec3::new(0.10, -0.76, -0.20 + w), Vec3::new(-0.12, -0.80, -0.08 - w)], 0.0)
        }
        _ => {
            // breaststroke
            let k = (i.phase * 0.5).sin();
            let o = (k * 0.5 + 0.5).powf(0.8);
            let arm = |m: f32| Vec3::new(m * (0.06 + 0.40 * o), 0.40 - 0.42 * o * o, -0.06 + 0.10 * o);
            let kick = (i.phase * 0.5 + 0.9).sin() * 0.5 + 0.5;
            (Quat::from_rotation_x(-1.02), Vec3::Y * 1.12, [arm(1.0), arm(-1.0)], [Vec3::new(0.12 + 0.14 * kick, -0.84 + 0.22 * kick, 0.10 * kick), Vec3::new(-0.12 - 0.14 * kick, -0.84 + 0.22 * kick, 0.10 * kick)], 0.95)
        }
    };
    b.p[0] = hip + if i.act == Act::Fall { shake } else { Vec3::ZERO };
    b.q[0] = body;
    b.q[1] = body * Quat::from_rotation_x(0.10);
    b.q[2] = body * Quat::from_rotation_x(0.20);
    b.q[4] = body * Quat::from_rotation_x(head);
    b.q[3] = b.q[2].slerp(b.q[4], 0.5);
    for k in 1..5 {
        b.place(k);
    }
    for k in 0..2 {
        let m = if k == 0 { 1.0 } else { -1.0 };
        let s = b.p[2] + b.q[2] * (b.rest(SIDE[k] + ARM) - b.rest(2));
        let w = s + body * arms[k] + if i.act == Act::Fall { shake.zxy() * 1.6 } else { Vec3::ZERO };
        let (hq, pole, f) = match i.act {
            // nakahawak sa mga tali
            Act::Chute => (body * Quat::from_euler(EulerRot::YXZ, 0.3 * m, 2.35, 0.0), body * Vec3::new(1.0 * m, -0.4, -0.25), if k == 0 { rifle.r } else { rifle.l }.map_or(loose(rifle, k), |g| g.f)),
            Act::Fall => (body * Quat::from_euler(EulerRot::YXZ, 0.2 * m, 0.6, 0.9 * m), body * Vec3::new(m, -0.55, 0.35), [Quat::IDENTITY; 15]),
            _ => (body * Quat::from_euler(EulerRot::YXZ, 0.0, 1.0, 0.5 * m), body * Vec3::new(m, -0.7, 0.2), [Quat::IDENTITY; 15]),
        };
        b.arm(k, w, hq, &f, pole, Vec3::new(0.0, if i.act == Act::Chute { 0.35 } else { 0.10 }, 0.0));
        let l = b.p[0] + body * Vec3::new(0.0, 0.0, 0.0) + body * legs[k];
        let fq = body * Quat::from_euler(EulerRot::YXZ, -0.2 * m, -0.75, 0.0);
        b.leg(k, l, fq, 0.15, body * Vec3::new(0.15 * m, -0.15, -1.0));
    }
    // nakasukbit sa likod ang baril
    let gun = Transform { translation: b.p[2] + b.q[2] * Vec3::new(0.03, 0.10, 0.19), rotation: b.q[2] * Quat::from_euler(EulerRot::YXZ, 1.5708, -0.95, 0.0), scale: Vec3::ONE };
    (b.done(), gun, Vec3::ZERO)
}

/// Dalawang braso lang para sa sariling view: ang mata ay nasa (0, 0, 0) at ang baril ay ibinigay na.
/// `left` = usog ng kaliwang kamay habang nagre-reload; `mag` = 0-1 kung nasa magasin na ang kamay.
pub struct FpIn {
    pub gun: Transform,
    pub mag: f32,
    pub mag_at: Vec3,
    pub bolt: f32,
    /// Usog ng kaliwang kamay kasabay ng pump ng shotgun.
    pub slide: Vec3,
    pub free: Vec3,
    /// Umaakyat: gaano na (0-1).
    pub climb: Option<f32>,
}
pub fn first_person(rest: &Rest, hold: &Hold, rifle: &Hold, i: &FpIn) -> Joints {
    let mut b = Build::new(rest);
    let eye = b.rest(4) + Vec3::new(0.0, 0.065, -0.085);
    // balikat: mas mababa at nasa likod ng camera para hindi makita ang putol
    let off = -eye + Vec3::new(0.0, -0.05, 0.07);
    for p in &mut b.p {
        *p += off;
    }
    let g = i.gun;
    // hindi nakikita ang balikat, kaya ito ang inilalapit para laging umabot ang kamay sa baril
    let reach = |b: &mut Build, k: usize, w: Vec3| {
        let s = SIDE[k];
        b.p[2] = b.rest(2) + off;
        let a = b.p[2] + b.rest(s + ARM) - b.rest(2);
        let max = (b.len(s + ARM, s + FORE) + b.len(s + FORE, s + HAND)) * 0.94;
        let v = w - a;
        b.p[2] += v.normalize_or_zero() * (v.length() - max).max(0.0);
    };
    if let Some(t) = i.climb {
        // dalawang kamay sa gilid: abot, kapit, hatak, tulak
        for k in 0..2 {
            let m = if k == 0 { 1.0 } else { -1.0 };
            let t = (t - if k == 0 { 0.0 } else { 0.04 }).max(0.0);
            let v = |x: f32, y: f32, z: f32| Vec3::new(x * m, y, z);
            let w = keys(t, &[(0.0, v(0.24, -0.50, -0.26)), (0.16, v(0.16, -0.10, -0.46)), (0.26, v(0.17, -0.135, -0.45)), (0.52, v(0.20, -0.30, -0.36)), (0.74, v(0.25, -0.58, -0.12)), (1.0, v(0.26, -0.75, 0.0))]);
            reach(&mut b, k, w);
            let q = Quat::from_euler(EulerRot::YXZ, 0.30 * m, -1.15 - 0.25 * smooth(t / 0.3), 0.0);
            let f = loose(rifle, k).map(|q| Quat::IDENTITY.slerp(q, 1.0 - 0.5 * smooth(t / 0.16)));
            b.arm(k, w, q, &f, Vec3::new(0.8 * m, -0.7, 0.3), Vec3::new(0.0, 0.05, 0.12));
        }
        return b.done();
    }
    if let Some(r) = hold.r {
        let mut w = g.transform_point(r.p);
        // kanang kamay sa bolt ng riple
        if i.bolt > 0.0 {
            w += g.rotation * Vec3::new(0.035, 0.055, 0.03) * i.bolt;
        }
        reach(&mut b, 0, w);
        b.arm(0, w, g.rotation * r.q * Quat::from_rotation_z(-0.3 * i.bolt), &r.f, Vec3::new(0.85, -1.0, 0.25), Vec3::new(0.0, 0.0, 0.10));
    }
    let (w, q, f) = match hold.l {
        Some(l) => {
            let m = hold.m.unwrap_or(Grip { p: l.p.lerp(hold.r.map_or(l.p, |r| r.p), 0.55) + Vec3::new(-0.02, 0.0, 0.0), ..l });
            (g.transform_point(l.p + i.slide).lerp(g.transform_point(m.p + i.mag_at), i.mag), (g.rotation * l.q).slerp(g.rotation * m.q, i.mag), std::array::from_fn(|k| l.f[k].slerp(m.f[k], i.mag)))
        }
        None => (i.free, Quat::from_euler(EulerRot::YXZ, -0.4, 0.5, 0.3), loose(rifle, 1)),
    };
    reach(&mut b, 1, w);
    b.arm(1, w, q, &f, Vec3::new(-0.65, -1.0, 0.15), Vec3::new(0.0, 0.0, 0.18));
    b.done()
}

/// Mga entity ng buto sa isang na-spawn na tauhan.
pub struct Bones {
    e: Vec<Entity>,
    base: Transform,
    pub rest: Rest,
}
impl Bones {
    /// Hanapin ang mga buto sa ilalim ng `root`. None habang hindi pa tapos mag-load.
    pub fn find(root: Entity, kids: &Query<&Children>, data: &Query<(&Name, &Transform, &ChildOf)>) -> Option<Bones> {
        thread_local!(static NAMES: Vec<String> = bone_names());
        NAMES.with(|names| {
            let mut e = vec![Entity::PLACEHOLDER; N];
            for d in kids.iter_descendants(root) {
                if let Ok((n, ..)) = data.get(d)
                    && let Some(i) = names.iter().position(|b| b == n.as_str())
                {
                    e[i] = d;
                }
            }
            if e.contains(&Entity::PLACEHOLDER) {
                return None;
            }
            let mut base = Transform::IDENTITY;
            let mut p = data.get(e[0]).map(|d| d.2.parent()).ok();
            while let Some(x) = p.filter(|x| *x != root) {
                let Ok((_, t, up)) = data.get(x) else { break };
                base = *t * base;
                p = Some(up.parent());
            }
            let mut g = [Transform::IDENTITY; N];
            for i in 0..N {
                let l = *data.get(e[i]).ok()?.1;
                g[i] = if parent(i) == 99 { base * l } else { g[parent(i)] * l };
            }
            Some(Bones { e, base, rest: Rest(g.map(|t| (t.translation, t.rotation))) })
        })
    }
    pub fn apply<F: bevy::ecs::query::QueryFilter>(&self, pose: &Joints, nodes: &mut Query<&mut Transform, F>) {
        for b in 0..N {
            let (pp, pr) = if parent(b) == 99 { (self.base.translation, self.base.rotation) } else { pose[parent(b)] };
            if let Ok(mut n) = nodes.get_mut(self.e[b]) {
                let inv = pr.inverse();
                n.translation = inv * (pose[b].0 - pp);
                n.rotation = inv * pose[b].1;
            }
        }
    }
}
pub const CHEST: usize = 2;
pub const HEAD: usize = 4;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parents_match_names() {
        let n = bone_names();
        assert_eq!(n.len(), N);
        let p = |a: &str| n[parent(n.iter().position(|x| x == a).unwrap())].clone();
        assert_eq!(p("head"), "neck");
        assert_eq!(p("clav_l"), "chest");
        assert_eq!(p("hand_r"), "foret_r");
        assert_eq!(p("f21_l"), "hand_l");
        assert_eq!(p("f23_r"), "f22_r");
        assert_eq!(p("thigh_l"), "pelvis");
        assert_eq!(p("shin_r"), "thight_r");
        assert_eq!(p("toe_l"), "foot_l");
    }
}
