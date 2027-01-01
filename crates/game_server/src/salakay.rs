//! Invasion: sinasalakay ng isang panig ang buong isla, dalawang lugar bawat sektor, mula sa dagat hanggang sa bundok.
//! Kapag naagaw ang isang lugar, may `BAWI` na segundo ang nagtatanggol para mabawi ito. Kapag hindi, tuluyan na itong nawala at doon na
//! bumabalik ang sumasalakay. Panalo ang sumasalakay kapag nakuha ang lahat; talo kapag naubos ang buhay o oras nila.
use super::laro::{flat, ticks};
use super::*;

/// Kung saan puwedeng lumitaw sa isang lugar.
#[derive(Default, Clone)]
struct Pwesto {
    /// Sa loob ng lugar.
    loob: Vec<Vec3>,
    /// Sa labas: panig ng pinanggalingan ng sumasalakay, at ang kabila.
    labas: [Vec<Vec3>; 2],
}
#[derive(Default)]
pub(super) struct Lihim {
    k: [f32; LUGAR],
    pwesto: Vec<Pwesto>,
}
/// Segundo bago mapuno ulit ang nabuksang supply crate, pagitan ng mga eroplano, at pagitan ng pagdating ng bagong sasakyan.
const PUNO: u32 = 45;
const PADALA: f32 = 110.0;
const SASAKYAN: u32 = 40;
/// Buhay ng sumasalakay sa simula at dagdag sa bawat lugar na makuha, ayon sa dami ng tao sa panig nila.
const TIKET: (usize, usize) = (12, 2);

impl Game {
    fn bawat_panig(&self) -> usize {
        self.players.iter().flatten().count().div_ceil(2).max(4)
    }
    fn bukas(&self) -> impl Iterator<Item = usize> + use<> {
        let s = self.laban.salakay;
        (0..LUGAR).filter(move |k| s.bukas(*k))
    }
    /// Simula ng laban: mga may-ari, gamit, sasakyan at lugar ng pagbalik.
    pub(super) fn ihanda(&mut self, attack: u8) {
        self.laban.attack = attack;
        let mut puntos = [Punto::default(); LUGAR];
        for p in &mut puntos { p.owner = Some(1 - attack) }
        self.laban.salakay = Salakay { puntos, tiket: (self.bawat_panig() * TIKET.0) as u16, ..Default::default() };
        self.zone = Zone { from: (Vec2::ZERO, 1500.0), to: (Vec2::ZERO, 1500.0), start: 0, end: u32::MAX, stage: 0, dps: 0.0 };
        self.out.push((To::All, true, ServerMsg::Zone(self.zone)));
        self.lihim.salakay.pwesto = (0..LUGAR).map(|k| self.hanap(k)).collect();
        self.fill_loot();
        self.fill_cars();
        self.maglagay_ng_crate();
        self.supply = self.tick + ticks(40.0);
        self.bagong_sektor();
    }
    /// Mga bukas na lugar sa paligid ng bandila na nalalakad papunta rito.
    fn hanap(&mut self, k: usize) -> Pwesto {
        let flags = self.world.bandila;
        let at = flags[k];
        // ang sumasalakay ay galing sa nakaraang sektor; sa una, sa dagat sa timog-silangan
        let back = if k < 2 { Vec3::new(1000.0, 0.0, 1000.0) } else { (flags[k / 2 * 2 - 2] + flags[k / 2 * 2 - 1]) * 0.5 };
        let back = (back - at).with_y(0.0).normalize_or(Vec3::X);
        let w = self.world.clone();
        let mut all = self.nav.abot(&w, at, 200.0);
        all.retain(|(p, _)| p.y > 0.5 && !w.overlaps(*p + Vec3::new(-0.7, 0.4, -0.7), *p + Vec3::new(0.7, 6.0, 0.7)) && w.normal(p.x, p.z).y > 0.86);
        let mut rng = rand::rng();
        let mut pick = |from: f32, to: f32, side: f32| {
            let mut l: Vec<(f32, Vec3)> = all.iter().filter(|(p, walk)| (from..to).contains(&flat(*p, at)) && *walk < to * 2.6).map(|(p, _)| ((*p - at).with_y(0.0).normalize_or(Vec3::X).dot(back) * side + rng.random_range(0.0..0.35), *p)).collect();
            l.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut out: Vec<Vec3> = vec![];
            for (_, p) in l {
                if out.len() < 26 && out.iter().all(|q| flat(*q, p) > 5.0) { out.push(p) }
            }
            out
        };
        let loob = pick(SAKOP_R + 8.0, 78.0, -0.3);
        let labas = [1.0, -1.0].map(|side| {
            // mas malapit ang sumasalakay, para hindi sila maubos sa daan
            let l = if side > 0.0 { pick(64.0, 98.0, side) } else { pick(105.0, 145.0, side) };
            if l.len() > 5 { l } else { pick(62.0, 190.0, side) }
        });
        Pwesto { loob, labas }
    }
    /// Tatlong supply crate sa bawat lugar.
    fn maglagay_ng_crate(&mut self) {
        let mut rng = rand::rng();
        self.crates.clear();
        self.cargo = None;
        for b in self.world.bandila {
            let n = self.crates.len();
            for t in 0..900 {
                if self.crates.len() >= n + 3 { break }
                let r = rng.random_range(5.0..18.0 + t as f32 * 0.05);
                let at = Vec2::new(b.x, b.z) + Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU)) * r;
                if self.crates[n..].iter().any(|c| Vec2::new(c.pos.x, c.pos.z).distance(at) < 9.0) || self.cars.iter().any(|c| Vec2::new(c.car.pos.x, c.car.pos.z).distance(at) < 6.0) { continue }
                if let Some(pos) = self.clear_spot(at, 3.0) {
                    self.crates.push(Krate { pos, yaw: rng.random_range(-3.1..3.1), air: false, tick: 0, open: false, tank: false });
                }
            }
        }
        for (k, c) in self.crates.iter().enumerate() {
            self.out.push((To::All, true, ServerMsg::Crate { id: k as u8, k: *c }));
        }
    }
    /// Supply crate sa Invasion: puno ulit ang bala, benda, granada at baluti ng klase.
    pub(super) fn punuin(&mut self, id: usize) {
        if self.cfg.laro != Laro::Salakay { return }
        let p = self.players[id].as_mut().unwrap();
        let s = &mut p.sim;
        for w in s.slots.iter().take(3).flatten() {
            if let Some(a) = w.stats().ammo {
                let n = &mut s.pool[a as usize];
                *n = (*n).max(a.max().min(w.stats().mag * 6));
            }
        }
        s.frags = s.frags.max(2);
        s.smokes = s.smokes.max(1);
        s.heals = [s.heals[0].max(3), s.heals[1].max(1)];
        let (_, _, _, vest, helmet) = KLASE[(p.klase as usize).min(KLASE.len() - 1)];
        if s.vest.0 <= vest { s.vest = (vest, VEST[vest as usize].1) }
        if s.helmet.0 <= helmet { s.helmet = (helmet, HELMET[helmet as usize].1) }
        s.sort_throw();
    }
    /// Eroplanong may dalang crate papunta sa isa sa mga pinaglalabanan.
    pub(super) fn padala(&mut self) {
        let mut rng = rand::rng();
        self.supply = self.tick + ticks(PADALA);
        let open: Vec<usize> = self.bukas().collect();
        if open.is_empty() { return }
        self.padala_sa(open[rng.random_range(0..open.len())]);
    }
    fn padala_sa(&mut self, k: usize) {
        if self.cargo.is_some() || self.crates.len() > 240 { return }
        let b = self.world.bandila[k];
        let mut rng = rand::rng();
        let spot = (0..300).find_map(|_| self.clear_spot(Vec2::new(b.x, b.z) + Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU)) * rng.random_range(8.0..45.0), 60.0));
        if let Some(p) = spot { self.ihulog(p, false) }
    }
    /// Bagong sasakyan sa isa sa mga lugar na ito, kung may malinis na puwesto.
    fn magparada(&mut self, kind: Ride, list: &[Vec3]) -> bool {
        if self.cars.len() >= 250 || list.is_empty() { return false }
        let mut rng = rand::rng();
        for _ in 0..40 {
            let p = list[rng.random_range(0..list.len())];
            let r = kind.stats().hull.iter().map(|h| h.0.hypot(h.1)).fold(1.0, f32::max) + kind.stats().radius;
            let free = self.world.push_but(p, r, p.y + 0.6, p.y + 3.0, &[]).0 == Vec2::ZERO
                && self.cars.iter().all(|c| flat(c.car.pos, p) > r + 4.0) && self.crates.iter().all(|c| flat(c.pos, p) > r + 1.5)
                && self.players.iter().flatten().all(|q| !q.alive || flat(q.sim.pos, p) > r + 1.5);
            if free && self.world.normal(p.x, p.z).y > 0.93 {
                let car = Car::park(kind, p.x, p.z, rng.random_range(-3.1..3.1), &self.world);
                self.add_car(car, rng.random_range(0..kind.stats().paints));
                return true;
            }
        }
        false
    }
    /// Simula ng sektor: bagong oras, at tig-isang tanke at mga sasakyan ang magkabilang panig.
    fn bagong_sektor(&mut self) {
        self.laban.end = self.tick + Laro::Salakay.secs() * TICK_HZ;
        for (n, k) in self.bukas().enumerate().collect::<Vec<_>>() {
            let p = self.lihim.salakay.pwesto[k].clone();
            for list in [&p.labas[0], &p.loob] {
                if n == 0 { self.magparada(Ride::Tank, list); }
                self.magparada(Ride::Jeep, list);
                self.magparada(Ride::Pickup, list);
            }
        }
        self.sabihin_laban();
    }

    /// Lugar ng pagbalik, at saan haharap.
    pub(super) fn lugar_salakay(&mut self, id: usize) -> (Vec3, Vec2) {
        let s = self.laban.salakay;
        let p = self.players[id].as_ref().unwrap();
        let (me, bot) = (p.squad, p.bot.is_some());
        let atake = me == self.laban.attack;
        let mut k = p.saan as usize;
        if bot || !s.puwede(k, atake) {
            // kung saan mas kailangan at mas kaunti ang kakampi
            let busy = |k: usize| self.players.iter().enumerate().filter(|(i, q)| *i != id && q.as_ref().is_some_and(|q| q.squad == me && q.alive && if q.bot.is_some() { q.saan as usize == k } else { flat(q.sim.pos, self.world.bandila[k]) < 150.0 })).count() as f32;
            let need = |k: usize| busy(k) / if s.puntos[k].owner == Some(me) { 1.0 } else { 1.7 };
            k = self.bukas().min_by(|a, b| need(*a).total_cmp(&need(*b))).unwrap_or(s.sektor as usize * 2 % LUGAR);
            if bot { self.players[id].as_mut().unwrap().saan = k as u8 }
        }
        let at = self.world.bandila[k];
        let foe = self.players.iter().flatten().any(|q| q.alive && q.squad != me && flat(q.sim.pos, at) < SAKOP_R + 6.0);
        let pw = &self.lihim.salakay.pwesto[k];
        let ours = s.puntos[k].owner == Some(me) && (s.nakuha(k) || !atake) && !foe;
        let list = if ours { &pw.loob } else { &pw.labas[!atake as usize] };
        let spot = self.pinakamaganda(id, list.iter().map(|p| (*p, 0.0))).unwrap_or(at);
        (spot, Vec2::new(at.x, at.z))
    }

    pub(super) fn step_salakay(&mut self) {
        let att = self.laban.attack;
        let old = self.laban.salakay;
        let mut changed = false;
        for k in self.bukas().collect::<Vec<_>>() {
            let at = self.world.bandila[k];
            // nakababa lang sa sasakyan ang nakakaagaw
            let mut n = [0i32; 2];
            for p in self.players.iter().flatten().filter(|p| p.alive && p.sim.mode == Mode::Walk && flat(p.sim.pos, at) < SAKOP_R && (p.sim.pos.y - at.y).abs() < 14.0) { n[p.squad as usize & 1] += 1 }
            let v = &mut self.lihim.salakay.k[k];
            let s = &mut self.laban.salakay;
            let q = &mut s.puntos[k];
            let more = n[0] - n[1];
            if n == [0, 0] {
                *v = (*v - DT * 0.05).max(0.0);
            } else if more != 0 {
                // mas marami ang siyang umaagaw; mas malaki ang lamang, mas mabilis
                let t = (more < 0) as u8;
                let speed = DT / if t == att { 9.0 } else { 12.0 } * (1.0 + 0.4 * (more.abs().min(5) - 1) as f32);
                if q.owner == Some(t) {
                    *v = (*v - speed).max(0.0);
                } else {
                    q.by = Some(t);
                    *v += speed;
                    if *v >= 1.0 {
                        (*v, q.owner, q.by) = (0.0, Some(t), None);
                        s.kandado[k] = if t == att { self.tick + BAWI * TICK_HZ } else { 0 };
                    }
                }
            }
            if *v == 0.0 { q.by = None }
            q.k = (*v * 100.0) as u8;
            changed |= q.owner != old.puntos[k].owner || q.by != old.puntos[k].by;
            // tapos na ang palugit; hinihintay lang kung binabawi na ngayon
            if s.kandado[k] > 0 && self.tick >= s.kandado[k] && *v == 0.0 {
                s.kandado[k] = 0;
                s.kuha |= 1 << k;
                changed = true;
            }
        }
        let new: Vec<usize> = (0..LUGAR).filter(|k| self.laban.salakay.nakuha(*k) && !old.nakuha(*k)).collect();
        for k in new {
            self.laban.score[att as usize & 1] += 1;
            self.laban.salakay.tiket += (self.bawat_panig() * TIKET.1) as u16;
            self.padala_sa(k);
        }
        let s = self.laban.salakay;
        if self.bukas().next().is_none() {
            if s.kuha.count_ones() as usize == LUGAR { return self.tapos(Some(att)) }
            self.laban.salakay.sektor += 1;
            return self.bagong_sektor();
        }
        // ubos na ang buhay o oras; hinihintay muna ang hawak na nila
        let held = self.bukas().any(|k| s.puntos[k].owner == Some(att) || s.puntos[k].by == Some(att));
        let fighting = self.players.iter().flatten().any(|p| p.alive && p.squad == att);
        if s.tiket == 0 && !fighting || self.tick >= self.laban.end && !held { return self.tapos(Some(1 - att)) }
        if changed { self.sabihin_laban() }
        if self.tick % 30 == 0 { self.punuin_mga_crate() }
        if self.tick % (SASAKYAN * TICK_HZ) == 0 { self.palitan_mga_sasakyan() }
    }
    fn punuin_mga_crate(&mut self) {
        for k in 0..self.crates.len() {
            let c = self.crates[k];
            if !c.open || c.air || self.tick < c.tick + PUNO * TICK_HZ { continue }
            // alisin ang mga natira sa paligid para hindi maipon
            for l in &mut self.loot {
                if l.is_some_and(|l| unpack_pos(l.pos).distance(c.pos) < 2.2) { *l = None }
            }
            self.crates[k].open = false;
            self.out.push((To::All, true, ServerMsg::Crate { id: k as u8, k: self.crates[k] }));
        }
    }
    fn palitan_mga_sasakyan(&mut self) {
        let mut rng = rand::rng();
        for k in self.bukas().collect::<Vec<_>>() {
            let p = self.lihim.salakay.pwesto[k].clone();
            for list in [&p.labas[0], &p.loob] {
                let near = self.cars.iter().filter(|c| c.hp > 0.0 && c.car.kind != Ride::Tank && c.seats.iter().all(|s| s.is_none()) && list.iter().any(|q| flat(*q, c.car.pos) < 25.0)).count();
                if near < 2 { self.magparada([Ride::Jeep, Ride::Pickup, Ride::Motor][rng.random_range(0..3)], list); }
            }
        }
    }

    /// Mga bot: sa lugar na iniatas sa kanila, o sa iba kapag tapos na roon.
    pub(super) fn utos_salakay(&mut self) {
        let s = self.laban.salakay;
        let flags = self.world.bandila;
        let open: Vec<usize> = self.bukas().collect();
        let mut rng = rand::rng();
        for p in self.players.iter_mut().flatten().filter(|p| p.alive) {
            let Some(b) = &mut p.bot else { continue };
            if !open.contains(&(p.saan as usize)) {
                let at = p.sim.pos;
                let Some(k) = open.iter().copied().min_by(|a, b| (flat(flags[*a], at)).total_cmp(&flat(flags[*b], at))) else { continue };
                p.saan = k as u8;
            }
            let k = p.saan as usize;
            // kapag hawak na at tahimik, ang ilan ay lilipat sa kabilang lugar na hindi pa
            if s.puntos[k].owner == Some(p.squad) && s.puntos[k].by.is_none() && p.squad == self.laban.attack && rng.random_bool(0.004)
                && let Some(o) = open.iter().find(|o| s.puntos[**o].owner != Some(p.squad)) { p.saan = *o as u8 }
            b.utos = Some((flags[p.saan as usize], SAKOP_R * 0.65, false));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bago(fill: usize) -> Game {
        let mut g = Game::new(Config { fill, lobby: 0.5, laro: Laro::Salakay, ..Default::default() });
        g.fill_bots();
        g
    }
    fn tayo(g: &mut Game, id: usize, at: Vec3) {
        let y = g.world.height(at.x, at.z);
        let s = &mut g.players[id].as_mut().unwrap().sim;
        (s.pos, s.vel) = (at.with_y(y + 0.02), Vec3::ZERO);
    }
    fn takbo(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 60.0) as u32 { g.step(); g.out.clear() }
    }
    fn dalawa() -> Game {
        let mut g = bago(0);
        g.join(1, None);
        g.join(2, None);
        takbo(&mut g, 7.0);
        assert_eq!(g.phase, Phase::Playing);
        g
    }
    #[test]
    fn every_place_has_a_flag_crates_and_ways_in() {
        let mut g = bago(20);
        takbo(&mut g, 1.0);
        let w = g.world.clone();
        for k in 0..LUGAR {
            let b = w.bandila[k];
            let poi = w.pois.iter().find(|p| p.0 == SUNOD[k]).unwrap().1;
            let p = g.lihim.salakay.pwesto[k].clone();
            let n = g.crates.iter().filter(|c| flat(c.pos, b) < 70.0).count();
            let loot = g.loot.iter().flatten().filter(|l| flat(unpack_pos(l.pos), b) < 130.0).count();
            println!("{} {}: bandila {b:.0} ({:.0} m mula sa gitna) loob {} labas {} {} crate {n} gamit {loot}", (b'A' + k as u8) as char, SUNOD[k], flat(b, poi), p.loob.len(), p.labas[0].len(), p.labas[1].len());
            assert!(flat(b, poi) < 60.0 && p.loob.len() > 7 && p.labas.iter().all(|l| l.len() > 7) && n >= 3 && loot > 5, "{}", SUNOD[k]);
            // nararating ng bot ang bandila mula sa bawat labas
            for from in p.labas.iter().flat_map(|l| l.iter().step_by(6)) {
                let (mut at, mut ok) = (*from, false);
                for _ in 0..40 {
                    let mut r = g.nav.route(&w, at, b);
                    while r.len() > 1 && flat(*r.last().unwrap(), at) < 14.0 { r.pop(); }
                    let p = g.nav.local(&w, at, *r.last().unwrap());
                    let Some(q) = p.first() else { break };
                    at = *q;
                    if flat(at, b) < SAKOP_R * 0.7 { ok = true; break }
                }
                assert!(ok, "{} hindi marating mula {from:.0}, hanggang {at:.0}", SUNOD[k]);
            }
        }
    }
    #[test]
    fn a_taken_place_can_be_won_back_for_two_minutes_then_is_lost() {
        let mut g = dalawa();
        let att = g.players.iter().position(|p| p.as_ref().is_some_and(|p| p.squad == g.laban.attack)).unwrap();
        let def = 1 - att;
        assert_eq!(att, 0, "ang unang panig ang unang sumasalakay");
        let (a, d) = (g.players[att].as_ref().unwrap().squad, g.players[def].as_ref().unwrap().squad);
        let [x, y] = [g.world.bandila[0], g.world.bandila[1]];
        let far = g.world.bandila[9];
        let s = |g: &Game| g.laban.salakay;
        assert!(!s(&g).puwede(2, true) && s(&g).puwede(9, false));
        // naagaw, at nabawi bago maubos ang palugit
        tayo(&mut g, def, far);
        tayo(&mut g, att, x);
        takbo(&mut g, 12.5);
        assert_eq!(s(&g).puntos[0].owner, Some(a));
        assert!(s(&g).kandado[0] > 0 && !s(&g).nakuha(0));
        takbo(&mut g, 60.0);
        tayo(&mut g, att, far);
        tayo(&mut g, def, x);
        takbo(&mut g, 12.5);
        assert_eq!((s(&g).puntos[0].owner, s(&g).kandado[0]), (Some(d), 0));
        // naagaw ulit at hindi nabawi: tuluyan nang nawala, at doon na makakabalik ang sumasalakay
        tayo(&mut g, def, far);
        tayo(&mut g, att, x);
        takbo(&mut g, 12.5);
        tayo(&mut g, att, y);
        takbo(&mut g, 106.0);
        assert!(!s(&g).nakuha(0));
        takbo(&mut g, 15.0);
        assert!(s(&g).nakuha(0) && !s(&g).puwede(0, false) && g.laban.score[a as usize] == 1);
        g.players[att].as_mut().unwrap().saan = 0;
        let tickets = s(&g).tiket;
        g.players[att].as_mut().unwrap().shield = 0;
        assert!(g.damage(Some(def), att, 900.0, Cause::Gun(WeaponId::Ar4), Part::Body, None));
        assert_eq!(s(&g).tiket, tickets - 1);
        takbo(&mut g, BALIK[0] as f32 + 0.2);
        let p = g.players[att].as_ref().unwrap();
        assert!(p.alive && flat(p.sim.pos, x) < 80.0, "dapat sa Pier bumalik");
        // tumayo sa nawala na: hindi na mababawi; ang susunod na sektor ay bumubukas pagkatapos ng dalawa
        tayo(&mut g, def, x);
        takbo(&mut g, 14.0);
        assert_eq!(s(&g).puntos[0].owner, Some(a));
        for _ in 0..60 * 150 { if s(&g).sektor == 1 { break } g.step(); g.out.clear() }
        assert_eq!(s(&g).sektor, 1);
        assert!(s(&g).puwede(2, true) && s(&g).bukas(3));
        // sa susunod na laban, ang kabilang panig naman ang sasalakay
        let old = g.laban.attack;
        g.tapos(Some(0));
        takbo(&mut g, 17.0);
        assert!(g.phase == Phase::Playing && g.laban.attack == 1 - old && s(&g).sektor == 0 && s(&g).kuha == 0);
    }
    #[test]
    fn supply_crates_refill_the_player_and_themselves() {
        let mut g = dalawa();
        let k = g.crates.iter().position(|c| !c.air).unwrap();
        let at = g.crates[k].pos;
        tayo(&mut g, 0, at + Vec3::X * 1.4);
        let gun = g.players[0].as_ref().unwrap().sim.slots[0].unwrap();
        let ammo = gun.stats().ammo.unwrap() as usize;
        g.players[0].as_mut().unwrap().sim.pool[ammo] = 0;
        g.open(0, k);
        assert!(g.crates[k].open && g.players[0].as_ref().unwrap().sim.pool[ammo] >= gun.stats().mag * 3);
        takbo(&mut g, PUNO as f32 + 1.0);
        assert!(!g.crates[k].open);
    }
    #[test]
    fn bots_fight_a_whole_invasion() {
        let mut wins = [0; 2];
        for round in 0..3 {
            let mut g = bago(40);
            let (mut win, mut kills, mut worst, mut sum, mut steps) = (None, 0, 0f32, 0f64, 0u32);
            let mut log = vec![];
            let mut old = g.laban.salakay;
            let (mut lost, mut back, mut boxed) = (0, 0, 0);
            for t in 0..60 * 60 * 70 {
                let s = std::time::Instant::now();
                g.step();
                let ms = s.elapsed().as_secs_f32() * 1000.0;
                if g.phase == Phase::Playing { worst = worst.max(ms); sum += ms as f64; steps += 1 }
                for (_, _, x) in g.out.drain(..) {
                    match x {
                        ServerMsg::Kill { cause, .. } => { kills += 1; boxed += (cause == Cause::Zone) as i32 }
                        ServerMsg::Match { phase: Phase::Ended(w), .. } => win = Some((w, t / 60)),
                        _ => {}
                    }
                }
                let n = g.laban.salakay;
                for k in 0..LUGAR {
                    if n.puntos[k].owner != old.puntos[k].owner && g.phase == Phase::Playing && old.puntos[k].owner.is_some() { if n.puntos[k].owner == Some(g.laban.attack) { lost += 1 } else { back += 1 } }
                    if n.nakuha(k) && !old.nakuha(k) { log.push(format!("{} {}:{:02} ({})", SUNOD[k], t / 3600, t / 60 % 60, n.tiket)) }
                }
                old = n;
                if win.is_some() { break }
            }
            let att = g.laban.attack;
            println!("#{round}: panalo {win:?} (umaatake {att}) kills {kills} sa labas {boxed} naagaw {lost} nabawi {back} tiket {} sasakyan {} crate {} gamit {}; {log:?}; tick {:.2} ms, pinakamabagal {worst:.1}", g.laban.salakay.tiket, g.cars.len(), g.crates.len(), g.loot.len(), sum / steps.max(1) as f64);
            assert!(win.is_some() && kills > 60 && lost > 0);
            if let Some((Some(w), _)) = win { wins[(w != att) as usize] += 1 }
        }
        println!("panalo ng umaatake at nagtatanggol: {wins:?}");
    }
}
