//! Kalaban na computer: tumatalon sa eroplano, naghahanap ng gamit, lumalaban, nagpapagaling at humahabol sa zone.
use crate::nav::Nav;
use rand::Rng;
use shared::net::Zone;
use shared::*;

pub struct Seen {
    pub id: u8,
    pub squad: u8,
    pub pos: Vec3,
    pub vel: Vec3,
    pub chest: Vec3,
    pub walk: bool,
    pub down: bool,
    pub bot: bool,
}
/// Lahat ng nakikita ng bot sa isang tick.
pub struct Scene<'a> {
    pub others: &'a [Seen],
    pub world: &'a World,
    pub smokes: &'a [Vec3],
    pub zone: Zone,
    pub tick: f32,
}

pub struct Bot {
    skill: f32,
    yaw: f32,
    pitch: f32,
    target: Option<u8>,
    seen_for: f32,
    lost_for: f32,
    last_pos: Vec3,
    route: Vec<Vec3>,
    path: Vec<Vec3>,
    goal: Vec3,
    repath: f32,
    strafe: f32,
    strafe_t: f32,
    burst: f32,
    err: Vec2,
    err_t: f32,
    think: u8,
    stuck: f32,
    drop: Vec3,
    jump_at: f32,
    pub want: Option<Loot>,
    want_t: f32,
    pub skip: Vec<u16>,
    pub alert: Option<Vec3>,
    pub pick: Option<u16>,
    /// Sa maliliit na mapa: pupuntahan, gaano kalapit dapat, at kung hahawakan ang USE doon.
    pub utos: Option<(Vec3, f32, bool)>,
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    a - (a / t).round() * t
}
fn flat(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

impl Bot {
    pub fn new(skill: f32) -> Bot {
        Bot {
            skill, yaw: 0.0, pitch: 0.0, target: None, seen_for: 0.0, lost_for: 9.0, last_pos: Vec3::ZERO, route: vec![], path: vec![], goal: Vec3::ZERO, repath: 0.0, strafe: 1.0, strafe_t: 0.0, burst: 0.0,
            err: Vec2::ZERO, err_t: 0.0, think: 0, stuck: 0.0, drop: Vec3::ZERO, jump_at: 0.0, want: None, want_t: 0.0, skip: vec![], alert: None, pick: None, utos: None,
        }
    }
    /// Bagong laban: pumili ng babagsakan.
    pub fn reset(&mut self, w: &World, rng: &mut impl Rng) {
        let at = if rng.random_bool(0.72) {
            let p = w.pois[rng.random_range(0..w.pois.len())].1;
            // malapit sa isang tiyak na gamit sa lugar na iyon
            let near: Vec<&Vec3> = w.loot.iter().filter(|l| flat(**l, p) < 130.0).collect();
            if near.is_empty() { p } else { *near[rng.random_range(0..near.len())] }
        } else {
            w.loot[rng.random_range(0..w.loot.len())]
        };
        // sa bukas na lupa bumagsak, hindi sa bubong
        let mut open = at;
        for k in 0..60 {
            let r = 5.0 + k as f32 * 0.4;
            let q = Vec2::new(at.x, at.z) + Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU)) * r;
            let g = w.height(q.x, q.y);
            let p = Vec3::new(q.x, g, q.y);
            if g > 0.3 && !w.overlaps(p + Vec3::new(-1.6, 0.6, -1.6), p + Vec3::new(1.6, 14.0, 1.6)) {
                open = p;
                break;
            }
        }
        let at = open;
        *self = Bot { drop: at, jump_at: rng.random_range(120.0..430.0), think: rng.random_range(0..12), ..Bot::new(self.skill) };
    }

    /// Nagsimula ang bagong buhay sa maliit na mapa.
    pub fn panimula(&mut self, yaw: f32, _skill: f32) {
        (self.yaw, self.utos) = (yaw, None);
    }
    /// Pilitin ang babagsakan (para sa demo).
    pub fn drop_at(&mut self, at: Vec3) {
        (self.drop, self.jump_at) = (at, 260.0);
    }
    #[cfg(test)]
    pub fn debug(&self) -> String {
        format!("next {:.1?} want {:?} path {} route {} goal {:.0} lost {:.0} target {:?}", self.path.last(), self.want.map(|w| w.item), self.path.len(), self.route.len(), self.goal, self.lost_for, self.target)
    }
    /// Halaga ng isang gamit para sa bot na ito.
    pub fn value(me: &PlayerSim, l: &Loot) -> f32 {
        let guns = me.slots[0].is_some() as u8 + me.slots[1].is_some() as u8;
        let uses = |a: Ammo| me.slots.iter().take(3).flatten().any(|w| w.stats().ammo == Some(a));
        match l.item {
            // mabigat na armas: pangalawa lang; hindi marunong mag-mortar ang bots
            Item::Gun(WeaponId::Mortar) | Item::Ammo(Ammo::A81) => 0.0,
            Item::Gun(WeaponId::Rpg) => if guns == 1 && me.slots[0] != Some(WeaponId::Rpg) { 5.0 } else { 0.0 },
            Item::Gun(w) if w.class() == 0 => [10.0, 4.0, 0.0][guns as usize] * if me.slots[0] == Some(w) { 0.0 } else { 1.0 },
            Item::Gun(_) => if me.slots[2].is_none() && guns < 2 { 4.0 } else { 0.0 },
            Item::Ammo(a) => if uses(a) && me.pool[a as usize] < a.pack() * 4 { 3.5 } else { 0.0 },
            Item::Vest(v) if v > me.vest.0 => 3.0 + v as f32,
            Item::Helmet(v) if v > me.helmet.0 => 3.0 + v as f32,
            Item::Bandage if me.heals[0] < 6 => 2.0,
            Item::Medkit if me.heals[1] < 2 => 3.0,
            Item::Frag if me.frags < 2 => 1.5,
            _ => 0.0,
        }
    }

    /// Walang kalaban at walang pinupuntahang gamit.
    pub fn idle(&self) -> bool {
        self.target.is_none() && self.want.is_none() && self.lost_for > 8.0
    }

    fn go(&mut self, to: Vec3) {
        if flat(to, self.goal) > 1.5 {
            self.goal = to;
            self.route.clear();
            self.path.clear();
            self.repath = 0.0;
        }
    }

    pub fn think(&mut self, me: &PlayerSim, id: u8, squad: u8, hp: f32, s: &Scene, nav: &mut Nav, rng: &mut impl Rng) -> Input {
        self.pick = None;
        match me.mode {
            Mode::Plane => {
                let left = flat(me.pos, self.drop);
                let going = Vec3::new(self.drop.x - me.pos.x, 0.0, self.drop.z - me.pos.z).dot(me.vel) > 0.0;
                let b = if left < self.jump_at || !going { if s.tick as u32 % 2 == 0 { btn::JUMP } else { 0 } } else { 0 };
                return Input { buttons: b, slot: 255, yaw: me.yaw, ..Default::default() };
            }
            Mode::Fall | Mode::Chute => {
                let d = self.drop - me.pos;
                self.yaw = (-d.x).atan2(-d.z);
                let l = flat(me.pos, self.drop);
                let b = if l > 14.0 { btn::FWD } else if me.mode == Mode::Chute { btn::BACK | btn::CROUCH } else { 0 };
                return Input { buttons: b, slot: 255, yaw: self.yaw, pitch: if l < me.pos.y * 0.45 { -1.0 } else { -0.1 }, ..Default::default() };
            }
            Mode::Walk | Mode::Ride => {}
        }
        let w = s.world;
        if me.down {
            // naghihintay ng kakampi
            (self.target, self.want, self.yaw) = (None, None, me.yaw);
            return Input { slot: 255, yaw: me.yaw, ..Default::default() };
        }
        let eye = me.eye();
        self.think = (self.think + 1) % 8;
        let gun = me.weapon();
        let has_gun = (0..3).any(|k| me.slots[k].is_some_and(|w| me.mag[k] + w.stats().ammo.map_or(0, |a| me.pool[a as usize]) > 0));
        if self.think == 0 {
            let fwd = look_dir(self.yaw, 0.0);
            let sight = (85.0 + 70.0 * self.skill) * if me.weapon().stats().scope { 1.7 } else { 1.0 };
            let blocked = |a: Vec3, b: Vec3| {
                s.smokes.iter().any(|c| {
                    let d = b - a;
                    let t = ((*c - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0);
                    (a + d * t).distance(*c + Vec3::Y * 1.5) < SMOKE_RADIUS * 0.75
                })
            };
            let mut near: Vec<(&Seen, f32)> = s.others.iter().filter(|o| o.id != id && o.squad != squad).map(|o| (o, o.pos.distance(me.pos))).filter(|(o, d)| *d < sight && (o.walk || *d < 90.0) && (!o.down || *d < 9.0)).collect();
            near.sort_by(|a, b| {
                let k = |x: &(&Seen, f32)| x.1 * if x.0.down { 4.0 } else if Some(x.0.id) == self.target { 0.6 } else { 1.0 };
                k(a).total_cmp(&k(b))
            });
            let best = near.iter().take(5).find(|(o, d)| {
                let v = o.chest - eye;
                let close = *d < 7.0 || Some(o.id) == self.target;
                (close || v.normalize().dot(fwd) > 0.42) && !blocked(eye, o.chest) && (w.line_of_sight(eye, o.chest) || w.line_of_sight(eye, o.chest + Vec3::Y * 0.42))
            });
            match best {
                Some((o, _)) => {
                    if self.target != Some(o.id) {
                        self.seen_for = 0.0;
                    }
                    self.target = Some(o.id);
                    self.last_pos = o.pos;
                    self.lost_for = 0.0;
                }
                None => {
                    if self.target.take().is_some() {
                        self.repath = 0.0;
                    }
                }
            }
        }
        self.seen_for += DT;
        self.lost_for += DT;
        self.repath -= DT;
        self.strafe_t -= DT;
        self.err_t -= DT;
        self.burst -= DT;
        self.want_t -= DT;

        let mut b = 0u16;
        let mut slot = 255;
        let target = self.target.and_then(|t| s.others.iter().find(|o| o.id == t));
        // napunta sa bubong: tumalon pababa
        if me.grounded && nav.above(w, me.pos) && !(has_gun && target.is_some()) {
            if self.strafe_t <= 0.0 || me.vel.length() < 0.5 && self.strafe_t < 2.0 {
                self.strafe_t = 3.0;
                let to = if self.goal == Vec3::ZERO { self.yaw + 0.3 } else { (me.pos.x - self.goal.x).atan2(me.pos.z - self.goal.z) };
                self.strafe = to + rng.random_range(-1.5..1.5);
            }
            self.path.clear();
            self.route.clear();
            self.yaw = self.strafe;
            return Input { buttons: btn::FWD | if me.vel.length() < 1.5 { btn::JUMP } else { 0 }, slot: 255, yaw: self.yaw, ..Default::default() };
        }
        let dist = target.map_or(999.0, |t| t.pos.distance(me.pos));
        let st = gun.stats();
        let (zc, zr) = (s.zone.to.0, s.zone.to.1);
        let (nc, nr) = s.zone.now(s.tick);
        let out = Vec2::new(me.pos.x, me.pos.z).distance(nc) > nr - 6.0;
        let (mut want_yaw, want_pitch, turn);

        // pinakamagandang hawak ayon sa layo
        if me.reload == 0.0 && me.heal == 0.0 && self.think == 1 {
            let score = |k: usize| {
                let Some(w) = me.slots[k] else { return -1.0 };
                let Some(a) = w.stats().ammo else { return 0.1 };
                if me.mag[k] == 0 && me.pool[a as usize] == 0 {
                    return -1.0;
                }
                let base: f32 = match w {
                    WeaponId::Vk12 => if dist < 14.0 { 6.0 } else { 0.6 },
                    WeaponId::Sm9 => if dist < 30.0 { 5.0 } else { 2.0 },
                    WeaponId::Lr7 | WeaponId::K30 | WeaponId::Dm14 => if dist > 45.0 && dist < 900.0 { 6.0 } else { 1.5 },
                    WeaponId::P12 | WeaponId::S38 => 1.0,
                    WeaponId::Rpg => if dist > 16.0 && dist < 85.0 { 5.5 } else { 0.3 },
                    WeaponId::Mortar => -1.0,
                    _ => 4.0,
                };
                base + if me.slot as usize == k { 0.8 } else { 0.0 } + if me.mag[k] == 0 { -2.0 } else { 0.0 }
            };
            let k = (0..4).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(3);
            if k as u8 != me.slot && score(k) >= 0.0 {
                slot = k as u8;
            }
        }

        if let Some(t) = target.filter(|_| has_gun || dist < 2.6) {
            if self.err_t <= 0.0 {
                self.err_t = rng.random_range(0.15..0.5);
                let e = (4.8 - 3.2 * self.skill).to_radians() * (0.55 + 1.5 * (-self.seen_for * 1.1).exp()) * (1.0 + (dist / 110.0));
                self.err = Vec2::new(rng.random_range(-e..e), rng.random_range(-e..e) * 0.7);
            }
            // unahan ang tumatakbo at itaas para sa bagsak ng bala; mas magaling, mas tumpak
            let aimed = if gun == WeaponId::Rpg { t.pos + Vec3::Y * 0.25 } else { t.chest };
            let (time, rise) = if gun.melee() || gun.throwable() { (0.0, 0.0) } else { (gun.flight(dist).0, gun.hold(dist) - gun.zeroed()) };
            let d = aimed + t.vel.with_y(0.0) * time * (0.55 + 0.45 * self.skill) - eye;
            want_yaw = (-d.x).atan2(-d.z) + self.err.x - me.punch[1] * 0.85;
            want_pitch = (d.y / d.length()).asin() + rise + self.err.y - me.punch[0] * 0.85;
            turn = 4.5 + 6.5 * self.skill;
            let off = Vec2::new(wrap(want_yaw - self.yaw), want_pitch - self.pitch).length();
            let react = 0.95 - 0.5 * self.skill;
            if self.burst < -1.0 {
                self.burst = if dist > 35.0 { rng.random_range(0.15..0.4) } else { rng.random_range(0.4..1.0) };
            }
            let steady = !st.scope || me.aim > 0.95;
            let melee = gun.melee();
            if self.seen_for > react && off < if melee { 0.5 } else { (3.0 / dist.max(3.0)).min(0.2) } && (melee || self.burst > -0.3 * (dist / 25.0).min(2.5)) && steady && (!melee || dist < 2.4) {
                b |= btn::FIRE;
                if !st.auto && me.trigger {
                    b &= !btn::FIRE;
                }
            }
            if dist > 11.0 || st.scope {
                b |= btn::AIM;
            }
            if self.strafe_t <= 0.0 {
                self.strafe_t = rng.random_range(0.35..1.3);
                self.strafe = [-1.0, 1.0, 1.0, -1.0, 0.0][rng.random_range(0..5)];
            }
            let right = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
            let ahead = look_dir(self.yaw, 0.0);
            let rush = (melee && dist > 1.4) || (gun == WeaponId::Vk12 && dist > 9.0) || (gun == WeaponId::Sm9 && dist > 26.0);
            if rush && nav.walkable(w, me.pos + ahead * 0.8) {
                b |= btn::FWD;
                if melee && dist > 4.0 {
                    b |= btn::SPRINT;
                }
            } else if self.utos.is_some_and(|u| flat(u.0, me.pos) > u.1.max(4.0)) && dist > if st.scope { 34.0 } else { 15.0 } && self.strafe >= 0.0 && nav.walkable(w, me.pos + ahead * 0.9) {
                // maliit na mapa: sumusulong habang bumabaril, pakaliwa't kanan
                b |= btn::FWD;
                if self.strafe > 0.0 && nav.walkable(w, me.pos + (right + ahead) * 0.6) { b |= btn::RIGHT }
            } else if self.strafe != 0.0 && dist < 70.0 && !melee {
                if nav.walkable(w, me.pos + right * self.strafe * 0.9) {
                    b |= if self.strafe > 0.0 { btn::RIGHT } else { btn::LEFT };
                } else {
                    self.strafe = -self.strafe;
                }
            } else if dist > 25.0 {
                b |= btn::CROUCH;
            }
            if me.mag.get(me.slot as usize).is_some_and(|m| *m == 0) && st.ammo.is_some_and(|a| me.pool[a as usize] > 0) {
                b |= btn::RELOAD;
            }
            self.want = None;
        } else {
            // ---- walang kalaban: gamot, zone, gamit, lakad ----
            let calm = self.lost_for > 3.0 && !out;
            if !has_gun {
                self.lost_for = self.lost_for.max(6.1);
            }
            if calm && me.heal == 0.0 && me.reload == 0.0 {
                if hp < 55.0 && me.heals[1] > 0 {
                    slot = 11;
                } else if hp < 72.0 && me.heals[0] > 0 {
                    slot = 10;
                }
            }
            // nakadown na kakampi: ang pinakamalapit na bot ang lalapit at bubuhay
            let fallen = s.others.iter().filter(|o| o.squad == squad && o.down && o.id != id).map(|o| (o, o.pos.distance(me.pos))).filter(|(_, d)| *d < 90.0).min_by(|a, b| a.1.total_cmp(&b.1));
            let fallen = fallen.filter(|(m, d)| (self.lost_for > 2.2 || !has_gun) && me.grounded && !s.others.iter().any(|o| o.id != id && o.squad == squad && !o.down && o.bot && o.pos.distance(m.pos) + 0.6 < *d));
            if let Some((m, d)) = fallen && d < 1.55 && w.line_of_sight(eye, m.pos + Vec3::Y * 0.35) {
                let v = m.pos - me.pos;
                self.yaw += wrap((-v.x).atan2(-v.z) - self.yaw) * 0.15;
                self.pitch += (-0.7 - self.pitch) * 0.1;
                self.stuck = 0.0;
                self.repath = 0.0;
                return Input { buttons: btn::USE | btn::CROUCH, slot: 255, yaw: self.yaw, pitch: self.pitch, ..Default::default() };
            }
            // tanim o defuse
            if let Some((at, r, true)) = self.utos && flat(at, me.pos) < r && (at.y - me.pos.y).abs() < 1.5 && me.grounded {
                self.stuck = 0.0;
                self.repath = 0.0;
                self.pitch += (-0.8 - self.pitch) * 0.1;
                return Input { buttons: btn::USE | btn::CROUCH, slot: 255, yaw: self.yaw, pitch: self.pitch, ..Default::default() };
            }
            let healing = me.heal > 0.0;
            let here = Vec2::new(me.pos.x, me.pos.z);
            if self.repath <= 0.0 || (self.path.is_empty() && self.repath < 1.5) {
                let far = here.distance(zc) > zr - 8.0;
                if let Some((m, _)) = fallen {
                    self.want = None;
                    self.go(m.pos);
                } else if far && (out || self.want.is_none()) {
                    // lugar sa loob ng susunod na zone
                    let inside = Vec2::new(self.goal.x, self.goal.z).distance(zc) < zr * 0.9;
                    if !inside {
                        let a = rng.random_range(0.0..std::f32::consts::TAU);
                        let r = zr * rng.random_range(0.0f32..0.75).sqrt();
                        let p = zc + Vec2::from_angle(a) * r;
                        self.go(Vec3::new(p.x, w.height(p.x, p.y), p.y));
                    }
                    self.want = None;
                } else if let Some((at, r, hold)) = self.utos.filter(|u| !(self.lost_for < 4.0 && has_gun && !u.2)) {
                    let there = flat(at, me.pos) < r;
                    if !there && flat(self.goal, at) > r {
                        let k = if hold { 0.0 } else { r * 0.7 };
                        self.go(at + Vec3::new(rng.random_range(-k..=k), 0.0, rng.random_range(-k..=k)));
                    } else if there && (flat(self.goal, me.pos) < 1.2 || flat(self.goal, at) > r) {
                        // maglibot sa binabantayan
                        self.go(at + Vec3::new(rng.random_range(-r..=r), 0.0, rng.random_range(-r..=r)) * 0.8);
                    }
                } else if let Some(l) = self.want {
                    self.go(net::unpack_pos(l.pos));
                } else if let Some(a) = self.alert.take().filter(|_| has_gun) {
                    self.go(a);
                } else if self.lost_for < 6.0 && has_gun {
                    self.go(self.last_pos);
                } else if flat(me.pos, self.goal) < 3.0 || self.goal == Vec3::ZERO {
                    // susunod na bahay sa loob ng zone
                    let mut best = Vec3::ZERO;
                    let mut score = f32::MAX;
                    for _ in 0..24 {
                        let p = w.loot[rng.random_range(0..w.loot.len())];
                        if Vec2::new(p.x, p.z).distance(zc) > zr * 0.92 || p.y - w.height(p.x, p.z) > 1.3 {
                            continue;
                        }
                        let k = flat(p, me.pos) + rng.random_range(0.0..90.0);
                        if k < score && k > 12.0 {
                            (best, score) = (p, k);
                        }
                    }
                    if score == f32::MAX {
                        let p = zc + Vec2::from_angle(rng.random_range(0.0..6.28)) * zr * rng.random_range(0.0..0.7);
                        best = Vec3::new(p.x, w.height(p.x, p.y), p.y);
                    }
                    self.go(best);
                }
                self.repath = rng.random_range(1.6..2.6);
                if self.route.is_empty() && flat(self.goal, me.pos) > 24.0 {
                    self.route = nav.route(w, me.pos, self.goal);
                }
                // pinong ruta hanggang sa puntong mga 18 m sa unahan
                while self.route.len() > 1 && flat(*self.route.last().unwrap(), me.pos) < 14.0 {
                    self.route.pop();
                }
                let next = self.route.last().copied().filter(|p| flat(*p, me.pos) < 60.0).unwrap_or(self.goal);
                self.path = nav.local(w, me.pos, next);
                if self.path.is_empty() && flat(me.pos, self.goal) > 3.0 {
                    self.goal = Vec3::ZERO;
                    if let Some(l) = self.want.take() {
                        self.skip.push(l.id);
                    }
                }
            }
            if let Some(l) = self.want {
                let p = net::unpack_pos(l.pos);
                if p.distance(me.pos) < 1.7 || (self.path.is_empty() && p.distance(me.pos + Vec3::Y * 0.6) < 2.4 && w.line_of_sight(eye, p + Vec3::Y * 0.1)) {
                    self.pick = Some(l.id);
                    self.want = None;
                    self.repath = 0.0;
                } else if self.want_t <= 0.0 || (self.path.is_empty() && self.route.is_empty() && self.repath < 1.55) {
                    self.skip.push(l.id);
                    self.want = None;
                    self.goal = Vec3::ZERO;
                }
            }
            while let Some(p) = self.path.last() {
                if flat(*p, me.pos) < 0.42 { self.path.pop(); } else { break }
            }
            let next = self.path.last().copied().unwrap_or(me.pos + look_dir(self.yaw, 0.0));
            let ahead = self.path.iter().rev().nth(5).copied().unwrap_or(next);
            let d = ahead - me.pos;
            want_yaw = if flat(ahead, me.pos) > 0.3 { (-d.x).atan2(-d.z) } else { self.yaw };
            want_pitch = 0.0;
            turn = 6.0;
            let mv = Vec3::new(next.x - me.pos.x, 0.0, next.z - me.pos.z).normalize_or_zero();
            let f = mv.dot(look_dir(self.yaw, 0.0));
            let r = mv.dot(Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin()));
            if !self.path.is_empty() && !(healing && !out) {
                if f > 0.38 { b |= btn::FWD }
                if f < -0.38 { b |= btn::BACK }
                if r > 0.38 { b |= btn::RIGHT }
                if r < -0.38 { b |= btn::LEFT }
                let long = self.path.len() > 14 || !self.route.is_empty();
                if f > 0.8 && long && self.lost_for > 2.0 {
                    b |= btn::SPRINT;
                }
                if me.vel.length() < 0.6 { self.stuck += DT } else { self.stuck = 0.0 }
                if self.stuck > 0.5 {
                    b |= btn::JUMP;
                    if self.stuck > 1.0 {
                        self.path.clear();
                        self.repath = 0.0;
                        self.stuck = 0.0;
                        self.goal = Vec3::ZERO;
                        if let Some(l) = self.want.take() {
                            self.skip.push(l.id);
                        }
                    }
                }
            } else if healing {
                b |= btn::CROUCH;
                want_yaw = self.yaw + 0.02;
            }
            if me.reload == 0.0
                && let Some((m, pool)) = me.rounds()
                && pool > 0
                && m * 3 < st.mag * 2
                && self.lost_for > 1.2
            {
                b |= btn::RELOAD;
            }
        }
        let k = 1.0 - (-turn * DT).exp();
        self.yaw = wrap(self.yaw + wrap(want_yaw - self.yaw) * k);
        self.pitch += (want_pitch - self.pitch) * k;
        Input { seq: 0, buttons: b, slot, yaw: self.yaw, pitch: self.pitch, view_tick: 0.0 }
    }

    /// Pumili ng gamit sa paligid (tinatawag ng server paminsan-minsan).
    pub fn shop<'a>(&mut self, me: &PlayerSim, near: impl Iterator<Item = &'a Loot>) {
        let armed = me.slots[0].is_some() || me.slots[2].is_some();
        if self.target.is_some() && armed || self.want.is_some() || me.mode != Mode::Walk {
            return;
        }
        if self.skip.len() > 40 {
            self.skip.drain(..20);
        }
        let mut best = 0.25;
        for l in near {
            let p = net::unpack_pos(l.pos);
            let d = p.distance(me.pos);
            if (p.y - me.pos.y).abs() > 1.6 || self.skip.contains(&l.id) {
                continue;
            }
            let v = Self::value(me, l) / (d + 4.0);
            if v > best {
                best = v;
                self.want = Some(*l);
                self.want_t = 4.0 + d * 0.5;
                self.repath = 0.0;
            }
        }
    }
}
