use rand::Rng;
use shared::*;
use std::collections::BinaryHeap;

const CELL: f32 = 0.5;

pub struct Nav {
    w: i32,
    h: i32,
    ox: f32,
    oz: f32,
    free: Vec<bool>,
}

impl Nav {
    pub fn new(world: &World) -> Nav {
        let [x0, x1, z0, z1] = world.bounds;
        let (w, h) = (((x1 - x0) / CELL) as i32, ((z1 - z0) / CELL) as i32);
        let mut n = Nav { w, h, ox: x0, oz: z0, free: vec![false; (w * h) as usize] };
        let r = RADIUS + 0.06;
        for i in 0..w * h {
            let c = n.center(i);
            n.free[i as usize] = !world.overlaps(c + Vec3::new(-r, 0.05, -r), c + Vec3::new(r, STAND_H, r));
        }
        // panatilihin lang ang abot mula sa spawn
        let start = n.nearest(world.spawns[0][0]);
        let mut seen = vec![false; n.free.len()];
        let mut stack = vec![start];
        seen[start as usize] = true;
        while let Some(c) = stack.pop() {
            for (k, _) in n.neighbors(c) {
                if !seen[k as usize] {
                    seen[k as usize] = true;
                    stack.push(k);
                }
            }
        }
        n.free = seen;
        n
    }
    fn center(&self, i: i32) -> Vec3 {
        Vec3::new(self.ox + ((i % self.w) as f32 + 0.5) * CELL, 0.0, self.oz + ((i / self.w) as f32 + 0.5) * CELL)
    }
    fn index(&self, p: Vec3) -> i32 {
        let x = (((p.x - self.ox) / CELL) as i32).clamp(0, self.w - 1);
        let z = (((p.z - self.oz) / CELL) as i32).clamp(0, self.h - 1);
        z * self.w + x
    }
    pub fn walkable(&self, p: Vec3) -> bool {
        self.free[self.index(p) as usize]
    }
    fn nearest(&self, p: Vec3) -> i32 {
        let c = self.index(p);
        if self.free[c as usize] {
            return c;
        }
        (0..self.w * self.h)
            .filter(|i| self.free[*i as usize])
            .min_by(|a, b| self.center(*a).distance_squared(p).total_cmp(&self.center(*b).distance_squared(p)))
            .unwrap_or(c)
    }
    fn neighbors(&self, c: i32) -> impl Iterator<Item = (i32, u32)> + '_ {
        let (x, z) = (c % self.w, c / self.w);
        let ok = move |dx: i32, dz: i32| {
            let (nx, nz) = (x + dx, z + dz);
            nx >= 0 && nz >= 0 && nx < self.w && nz < self.h && self.free[(nz * self.w + nx) as usize]
        };
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().filter_map(move |(dx, dz)| {
            let diag = dx != 0 && dz != 0;
            (ok(dx, dz) && (!diag || (ok(dx, 0) && ok(0, dz)))).then_some(((z + dz) * self.w + x + dx, if diag { 14 } else { 10 }))
        })
    }
    pub fn random(&self, rng: &mut impl Rng) -> Vec3 {
        loop {
            let i = rng.random_range(0..self.w * self.h);
            if self.free[i as usize] {
                return self.center(i);
            }
        }
    }
    /// A*; naka-reverse ang resulta para `pop()` lang ang kailangan.
    pub fn path(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let (s, g) = (self.nearest(from), self.nearest(to));
        let est = |c: i32| {
            let (dx, dz) = ((c % self.w - g % self.w).unsigned_abs(), (c / self.w - g / self.w).unsigned_abs());
            10 * dx.max(dz) + 4 * dx.min(dz)
        };
        let mut cost = vec![u32::MAX; self.free.len()];
        let mut prev = vec![-1i32; self.free.len()];
        let mut open = BinaryHeap::from([(std::cmp::Reverse(est(s)), s)]);
        cost[s as usize] = 0;
        while let Some((_, c)) = open.pop() {
            if c == g {
                break;
            }
            for (n, k) in self.neighbors(c) {
                let v = cost[c as usize] + k;
                if v < cost[n as usize] {
                    cost[n as usize] = v;
                    prev[n as usize] = c;
                    open.push((std::cmp::Reverse(v + est(n)), n));
                }
            }
        }
        let mut out = vec![];
        let mut c = g;
        while c != -1 && c != s {
            out.push(self.center(c));
            c = prev[c as usize];
        }
        out
    }
}

pub struct Seen {
    pub id: u8,
    pub team: Team,
    pub pos: Vec3,
    pub chest: Vec3,
    pub shield: bool,
}

pub struct Bot {
    skill: f32,
    yaw: f32,
    pitch: f32,
    target: Option<u8>,
    seen_for: f32,
    lost_for: f32,
    last_pos: Vec3,
    path: Vec<Vec3>,
    repath: f32,
    strafe: f32,
    strafe_t: f32,
    burst: f32,
    err: Vec2,
    err_t: f32,
    think: u8,
    stuck: f32,
    pub alert: Option<Vec3>,
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    a - (a / t).round() * t
}

impl Bot {
    pub fn new(skill: f32) -> Bot {
        Bot {
            skill, yaw: 0.0, pitch: 0.0, target: None, seen_for: 0.0, lost_for: 9.0, last_pos: Vec3::ZERO, path: vec![], repath: 0.0,
            strafe: 1.0, strafe_t: 0.0, burst: 0.0, err: Vec2::ZERO, err_t: 0.0, think: 0, stuck: 0.0, alert: None,
        }
    }
    pub fn respawned(&mut self, yaw: f32) {
        *self = Bot { yaw, ..Bot::new(self.skill) };
    }

    pub fn think(&mut self, me: &PlayerSim, team: Team, others: &[Seen], w: &World, nav: &Nav, rng: &mut impl Rng) -> Input {
        let eye = me.eye();
        self.think = (self.think + 1) % 6;
        if self.think == 0 {
            let fwd = look_dir(self.yaw, 0.0);
            let best = others
                .iter()
                .filter(|o| o.team != team && !o.shield)
                .filter(|o| {
                    let d = o.chest - eye;
                    let near = d.length() < 5.0 || Some(o.id) == self.target;
                    near || d.normalize().dot(fwd) > 0.45
                })
                .filter(|o| w.line_of_sight(eye, o.chest) || w.line_of_sight(eye, o.chest + Vec3::Y * 0.4))
                .min_by(|a, b| {
                    let k = |o: &Seen| o.pos.distance(me.pos) * if Some(o.id) == self.target { 0.6 } else { 1.0 };
                    k(a).total_cmp(&k(b))
                });
            match best {
                Some(o) => {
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

        let mut b = 0u16;
        let mut slot = 255;
        let target = self.target.and_then(|t| others.iter().find(|o| o.id == t));
        let dist = target.map_or(99.0, |t| t.pos.distance(me.pos));
        let id = me.weapon();
        let (want_yaw, want_pitch, turn);

        if let Some(t) = target {
            if self.err_t <= 0.0 {
                self.err_t = rng.random_range(0.15..0.45);
                let e = (3.4 - 2.6 * self.skill).to_radians() * (1.0 + 1.2 * (-self.seen_for * 1.4).exp());
                self.err = Vec2::new(rng.random_range(-e..e), rng.random_range(-e..e) * 0.7);
            }
            let d = t.chest - eye;
            want_yaw = (-d.x).atan2(-d.z) + self.err.x - me.punch[1] * 0.7;
            want_pitch = (d.y / d.length()).asin() + self.err.y - me.punch[0] * 0.7;
            turn = 6.0 + 7.0 * self.skill;
            let off = Vec2::new(wrap(want_yaw - self.yaw), want_pitch - self.pitch).length();
            let react = 0.5 - 0.28 * self.skill;
            if self.burst < -0.9 {
                self.burst = if dist > 16.0 { rng.random_range(0.2..0.45) } else { rng.random_range(0.5..1.0) };
            }
            let steady = id != WeaponId::Lr7 || me.aim > 0.95;
            if self.seen_for > react && off < (2.5 / dist.max(3.0)).min(0.2) && self.burst > -0.25 * (dist / 20.0) && steady {
                b |= btn::FIRE;
                if !id.stats().auto && me.trigger {
                    b &= !btn::FIRE;
                }
            }
            if dist > 14.0 || id == WeaponId::Lr7 {
                b |= btn::AIM;
            }
            if self.strafe_t <= 0.0 {
                self.strafe_t = rng.random_range(0.3..1.1);
                self.strafe = [-1.0, 1.0, 1.0, -1.0, 0.0][rng.random_range(0..5)];
            }
            let right = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
            if self.strafe != 0.0 {
                if nav.walkable(me.pos + right * self.strafe * 0.9) {
                    b |= if self.strafe > 0.0 { btn::RIGHT } else { btn::LEFT };
                } else {
                    self.strafe = -self.strafe;
                }
            } else if dist > 12.0 {
                b |= btn::CROUCH;
            }
            if me.ammo[0] == 0 && me.slot == 0 && dist < 15.0 {
                slot = 1;
            }
        } else {
            if self.path.is_empty() || self.repath <= 0.0 {
                let enemy: Vec<&Seen> = others.iter().filter(|o| o.team != team).collect();
                let goal = if let Some(a) = self.alert.take() {
                    a
                } else if self.lost_for < 3.0 {
                    self.last_pos
                } else if !enemy.is_empty() && rng.random_bool(0.6) {
                    let e = enemy[rng.random_range(0..enemy.len())];
                    e.pos + Vec3::new(rng.random_range(-7.0..7.0), 0.0, rng.random_range(-7.0..7.0))
                } else {
                    nav.random(rng)
                };
                self.path = nav.path(me.pos, goal);
                self.repath = rng.random_range(5.0..9.0);
            }
            while let Some(p) = self.path.last() {
                if Vec2::new(p.x - me.pos.x, p.z - me.pos.z).length() < 0.45 { self.path.pop(); } else { break }
            }
            let next = self.path.last().copied().unwrap_or(me.pos + look_dir(self.yaw, 0.0));
            let ahead = self.path.iter().rev().nth(5).copied().unwrap_or(next);
            let d = ahead - me.pos;
            want_yaw = if d.length() > 0.3 { (-d.x).atan2(-d.z) } else { self.yaw };
            want_pitch = 0.0;
            turn = 6.0;
            // galaw patungo sa susunod na punto kahit iba ang tinitingnan
            let mv = (next - me.pos).normalize_or_zero();
            let f = mv.dot(look_dir(self.yaw, 0.0));
            let r = mv.dot(Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin()));
            if !self.path.is_empty() {
                if f > 0.38 { b |= btn::FWD }
                if f < -0.38 { b |= btn::BACK }
                if r > 0.38 { b |= btn::RIGHT }
                if r < -0.38 { b |= btn::LEFT }
                if me.vel.length() < 0.6 { self.stuck += DT } else { self.stuck = 0.0 }
                if self.stuck > 0.6 {
                    self.path.clear();
                    self.stuck = 0.0;
                    b |= btn::JUMP;
                }
            }
            if me.slot != 0 && self.lost_for > 1.0 {
                slot = 0;
            }
            if me.ammo[me.slot as usize] * 2 < id.stats().mag && self.lost_for > 0.8 {
                b |= btn::RELOAD;
            }
        }
        let k = 1.0 - (-turn * DT).exp();
        self.yaw = wrap(self.yaw + wrap(want_yaw - self.yaw) * k);
        self.pitch += (want_pitch - self.pitch) * k;
        Input { seq: 0, buttons: b, slot, yaw: self.yaw, pitch: self.pitch, view_tick: 0.0 }
    }
}
