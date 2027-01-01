//! Team Deathmatch, Free for All, Capture Points at Bomb Site sa maliliit na mapa.
//! Dalawa ang panig (squad 0 at 1), o kanya-kanya sa Free for All. Bumabalik ang namatay, walang nakadown, at hindi nawawasak ang mga gusali.
use super::*;

pub(super) fn ticks(s: f32) -> u32 {
    (s * TICK_HZ as f32) as u32
}
pub(super) fn flat(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

/// Mga bagay na server lang ang nakakaalam.
#[derive(Default)]
pub(super) struct Lihim {
    /// Eksaktong bahagi na ng pag-agaw ng bawat punto, at ng pagtatanim o pag-defuse (0-1).
    k: [f32; 3],
    bomb: f32,
    /// Kailan magsisimula ang susunod na round, kapag tapos na ang ngayon.
    next: Option<u32>,
    /// Saang site pupunta ang mga bot sa round na ito.
    site: usize,
    pub(super) salakay: super::salakay::Lihim,
}

impl Game {
    pub(super) fn royale(&self) -> bool {
        self.cfg.laro.royale()
    }
    fn arena(&self) -> &Arena {
        &self.world.arenas[self.laban.arena as usize % self.world.arenas.len()]
    }
    /// Pumili ng mapa para sa susunod na laban.
    pub(super) fn pili_mapa(&mut self) {
        let n = self.world.arenas.len() as u8;
        let old = self.laban.arena;
        let a = if self.cfg.arena < n { self.cfg.arena } else { (old + rand::rng().random_range(1..n)) % n };
        self.laban = Laban { laro: self.cfg.laro, arena: a, attack: self.laban.attack, ..Default::default() };
    }
    pub(super) fn sabihin_laban(&mut self) {
        if !self.royale() {
            self.out.push((To::All, true, ServerMsg::Laban(self.laban)));
        }
    }
    fn zone_arena(&mut self) {
        let a = self.arena();
        let c = (a.mid, a.r);
        self.zone = Zone { from: c, to: c, start: 0, end: u32::MAX, stage: 1, dps: 25.0 };
        self.out.push((To::All, true, ServerMsg::Zone(self.zone)));
    }

    // ---- mga panig ----

    /// Hatiin nang patas: mananatili ang mga tao sa panig nila, at ang mga bot ang pampuno.
    pub(super) fn hati(&mut self) {
        if !self.cfg.laro.teams() {
            for (i, p) in self.players.iter_mut().enumerate() {
                if let Some(p) = p { p.squad = i as u8; }
            }
            return;
        }
        let total = self.players.iter().flatten().count();
        let mut n = [0usize; 2];
        for p in self.players.iter_mut().flatten().filter(|p| p.client.is_some()) {
            let t = p.panig.unwrap_or(if n[1] < n[0] { 1 } else { 0 });
            (p.panig, p.squad) = (Some(t), t);
            n[t as usize] += 1;
        }
        // ang bot na nasa tamang panig na ay hindi inililipat
        for keep in [true, false] {
            for p in self.players.iter_mut().flatten().filter(|p| p.client.is_none()) {
                let t = if keep { p.panig.filter(|t| n[*t as usize] < total.div_ceil(2)) } else if p.panig.is_none() { Some(if n[1] < n[0] { 1 } else { 0 }) } else { None };
                match t {
                    Some(t) => { (p.panig, p.squad) = (Some(t), t); n[t as usize] += 1; }
                    None if keep => p.panig = None,
                    None => {}
                }
            }
        }
    }
    /// Lumipat ng panig ang isang tao, kapalit ng isang bot kung mayroon.
    pub(super) fn lipat_panig(&mut self, id: usize) {
        if !self.cfg.laro.teams() || matches!(self.phase, Phase::Ended(_)) { return }
        let Some(p) = &self.players[id] else { return };
        let to = 1 - p.squad.min(1);
        let count = |t: u8, bots: bool| self.players.iter().flatten().filter(|p| p.squad == t && (bots || p.client.is_some())).count();
        if count(to, false) >= self.cfg.seats.div_ceil(2).max(1) { return }
        let bot = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some() && p.squad == to));
        if bot.is_none() && count(to, true) > count(1 - to, true) { return }
        for (i, t) in [Some((id, to)), bot.map(|b| (b, 1 - to))].into_iter().flatten() {
            let p = self.players[i].as_mut().unwrap();
            (p.panig, p.squad) = (Some(t), t);
            if self.phase == Phase::Playing && p.alive {
                p.alive = false;
                p.balik = Some(self.tick + ticks(RESPAWN as f32));
                self.laglag_bomba(i);
            } else if self.phase == Phase::Lobby {
                self.lobby_spawn(i);
            }
        }
        self.roster(&[]);
    }
    /// Sa gitna ng laban: palitan ng bot ang umalis, at alisin ang bot para sa dumating.
    pub(super) fn punuan(&mut self) {
        let want = self.cfg.fill.min(self.cfg.seats).min(self.cfg.laro.max() as usize);
        while self.players.iter().flatten().count() > want {
            let n = |t: u8| self.players.iter().flatten().filter(|p| p.squad == t).count();
            let big = if n(1) > n(0) { 1 } else { 0 };
            let teams = self.cfg.laro.teams();
            let Some(i) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some() && (!teams || p.squad == big))).or_else(|| self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some()))) else { break };
            self.remove(i);
        }
        while self.players.iter().flatten().count() < want {
            if !self.add_bot() { break }
        }
    }
    /// Panig at oras ng unang pagpasok ng sumali habang may laban.
    pub(super) fn sumali(&mut self, id: usize) {
        let n = |t: u8| self.players.iter().enumerate().filter(|(i, p)| *i != id && p.as_ref().is_some_and(|p| p.squad == t)).count();
        let t = if !self.cfg.laro.teams() { id as u8 } else if n(1) < n(0) { 1 } else { 0 };
        let p = self.players[id].as_mut().unwrap();
        (p.squad, p.late, p.alive) = (t, false, false);
        if self.cfg.laro.teams() { p.panig = Some(t) }
        p.balik = Some(self.tick + 60);
    }

    // ---- simula at pagbalik ----

    /// Pinakamagandang lugar para sa pagbalik: malayo at hindi tanaw ng kalaban.
    fn lugar(&self, id: usize) -> Vec3 {
        let a = self.arena();
        let me = self.players[id].as_ref().unwrap().squad;
        let own: &[Vec3] = if self.laban.laro.teams() { &a.spawns[me.min(1) as usize] } else { &[] };
        // sa Bomb Site at sa simula ng laban, sa sariling dulo lang
        let fixed = self.laban.laro == Laro::Bomba || self.laban.laro.teams() && self.phase != Phase::Playing;
        let own = if self.laban.laro == Laro::Bomba { &a.spawns[(me != self.laban.attack) as usize] } else { own };
        let list = own.iter().map(|p| (*p, 26.0)).chain(a.free.iter().filter(|_| !fixed).map(|p| (*p, 0.0)));
        self.pinakamaganda(id, list).unwrap_or(Vec3::new(a.mid.x, 4.0, a.mid.y))
    }
    /// Sa mga lugar na ito (at dagdag na halaga), ang pinakamalayo at hindi tanaw ng kalaban.
    pub(super) fn pinakamaganda(&self, id: usize, list: impl Iterator<Item = (Vec3, f32)>) -> Option<Vec3> {
        let mut rng = rand::rng();
        let me = self.players[id].as_ref().unwrap().squad;
        let foes: Vec<Vec3> = self.players.iter().flatten().filter(|p| p.alive && p.squad != me).map(|p| p.sim.eye()).collect();
        let mates: Vec<Vec3> = self.players.iter().enumerate().filter(|(i, p)| *i != id && p.as_ref().is_some_and(|p| p.alive)).map(|(_, p)| p.as_ref().unwrap().sim.pos).collect();
        let score = |(p, plus): (Vec3, f32), r: f32| {
            let near = foes.iter().map(|f| f.distance(p)).fold(70.0, f32::min);
            let seen = foes.iter().any(|f| f.distance(p) < 70.0 && self.world.line_of_sight(*f, p + Vec3::Y * 1.2));
            let full = mates.iter().any(|m| flat(*m, p) < 1.2);
            near + plus - if seen { 30.0 } else { 0.0 } - if full { 200.0 } else { 0.0 } + r
        };
        list.map(|s| (s.0, score(s, rng.random_range(0.0..14.0)))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0)
    }
    /// Buhayin sa maliit na mapa, dala ang klase niya.
    pub(super) fn isalang(&mut self, id: usize) {
        let (at, mid) = if self.cfg.laro == Laro::Salakay { self.lugar_salakay(id) } else { (self.lugar(id), self.arena().mid) };
        let mut rng = rand::rng();
        let tick = self.tick;
        let skill = self.cfg.skill;
        let world = self.world.clone();
        let p = self.players[id].as_mut().unwrap();
        p.sim = PlayerSim::spawn(at + Vec3::Y * 0.03, Vec3::ZERO, Mode::Walk);
        p.sim.yaw = (at.x - mid.x).atan2(at.z - mid.y);
        if p.bot.is_some() { p.klase = [0, 0, 1, 1, 2, 3, 3, 4, 5, 6, 7][rng.random_range(0..11)]; }
        p.sim.bihis(p.klase);
        (p.hp, p.alive, p.late, p.watch, p.balik) = (100.0, true, false, None, None);
        (p.fell, p.downs, p.helping) = (None, 0, None);
        p.shield = tick + ticks(SHIELD);
        p.history = [None; HISTORY];
        p.view = p.sim.pos;
        if let Some(b) = &mut p.bot {
            b.reset(&world, &mut rng);
            b.panimula(p.sim.yaw, skill);
        }
        self.out.push((To::All, true, ServerMsg::Spawned { id: id as u8 }));
    }
    pub(super) fn simulan(&mut self) {
        self.hati();
        for l in [&mut self.loot] { l.clear() }
        self.cars.clear();
        self.crates.clear();
        self.shells.clear();
        self.frags.clear();
        self.smokes.clear();
        self.bomba.clear();
        self.bomba_bago = true;
        self.fires.clear();
        self.liyab.clear();
        self.hulog.clear();
        self.sira.clear();
        self.world.buo();
        self.out.push((To::All, true, ServerMsg::MgaSira(vec![])));
        self.out.push((To::All, true, ServerMsg::MgaWasak(vec![])));
        (self.supply, self.cargo, self.plane) = (u32::MAX, None, None);
        self.zone_arena();
        let (laro, arena) = (self.laban.laro, self.laban.arena);
        let old = self.laban.attack;
        self.laban = Laban { laro, arena, end: self.tick + laro.secs() * TICK_HZ, ..Default::default() };
        self.lihim = Lihim::default();
        if laro == Laro::Salakay { self.ihanda(1 - old.min(1)) }
        for p in self.players.iter_mut().flatten() {
            (p.kills, p.deaths, p.place, p.alive) = (0, 0, 0, false);
        }
        if laro == Laro::Bomba {
            self.phase = Phase::Playing;
            // pang-larawan (KMP_ATAKE): ang tao ang may dalang bomba
            let men = std::env::var_os("KMP_ATAKE").and_then(|_| self.players.iter().flatten().find(|p| p.client.is_some()).map(|p| p.squad));
            self.laban.attack = men.unwrap_or_else(|| rand::rng().random_range(0..2));
            self.bagong_round();
        } else {
            for i in 0..MAX_PLAYERS {
                if self.players[i].is_some() { self.isalang(i) }
            }
            self.phase = Phase::Playing;
        }
        self.left = 0.0;
        self.roster(&[]);
        self.match_state();
        self.sabihin_laban();
    }
    fn bagong_round(&mut self) {
        let half = Laro::Bomba.goal() - 1;
        if self.laban.round as u16 == half { self.laban.attack = 1 - self.laban.attack }
        self.laban.round += 1;
        self.laban.freeze = self.tick + ticks(5.0);
        self.laban.end = self.laban.freeze + Laro::Bomba.secs() * TICK_HZ;
        self.lihim = Lihim { site: rand::rng().random_range(0..2), ..Default::default() };
        for l in [&mut self.smokes] { l.clear() }
        self.shells.clear();
        self.frags.clear();
        self.fires.clear();
        for p in self.players.iter_mut().flatten() { p.alive = false }
        for i in 0..MAX_PLAYERS {
            if self.players[i].is_some() { self.isalang(i) }
        }
        // tao muna ang magdadala ng bomba
        let att = self.laban.attack;
        let mut who: Vec<(bool, u8)> = self.players.iter().enumerate().filter_map(|(i, p)| p.as_ref().filter(|p| p.squad == att).map(|p| (p.bot.is_some(), i as u8))).collect();
        who.sort();
        let men = who.iter().filter(|w| !w.0).count();
        let k = who.get(rand::rng().random_range(0..men.max(1).min(who.len().max(1)))).map(|w| w.1);
        let pos = k.and_then(|k| self.players[k as usize].as_ref()).map_or(self.arena().spawns[0][0], |p| p.sim.pos);
        self.laban.bomb = Pampasabog { carrier: k, pos: pack_pos(pos), ..Default::default() };
        self.sabihin_laban();
    }

    // ---- habang naglalaro ----

    /// Tinatablan ba siya ngayon?
    pub(super) fn ligtas(&self, id: usize) -> bool {
        !self.royale() && self.players[id].as_ref().is_some_and(|p| self.tick < p.shield || self.lihim.next.is_some() || self.laban.frozen(self.tick as f32))
    }
    pub(super) fn laglag_bomba(&mut self, id: usize) {
        if self.laban.bomb.carrier == Some(id as u8) {
            let at = self.players[id].as_ref().map_or(Vec3::ZERO, |p| p.sim.pos);
            self.laban.bomb.carrier = None;
            self.laban.bomb.pos = pack_pos(at.with_y(self.world.floor(at, 0.2, at.y + 0.5)));
            self.sabihin_laban();
        }
    }
    /// May namatay: bilang, puntos at oras ng pagbalik.
    pub(super) fn patay(&mut self, to: usize, by: Option<usize>) {
        self.laglag_bomba(to);
        let sq = self.players[to].as_ref().unwrap().squad;
        self.players[to].as_mut().unwrap().deaths += 1;
        let killer = by.filter(|k| *k != to).and_then(|k| self.players[k].as_ref()).map(|p| p.squad).filter(|s| *s != sq);
        if self.laban.laro == Laro::Tdm && let Some(s) = killer {
            self.laban.score[s as usize & 1] += 1;
        }
        if self.laban.laro != Laro::Bomba {
            if self.laban.laro == Laro::Salakay && sq == self.laban.attack { self.laban.salakay.tiket = self.laban.salakay.tiket.saturating_sub(1) }
            let t = self.tick + ticks(if self.laban.laro == Laro::Salakay { BALIK[(sq != self.laban.attack) as usize] } else { RESPAWN } as f32);
            self.players[to].as_mut().unwrap().balik = Some(t);
            self.out.push((To::One(to as u8), true, ServerMsg::Balik { tick: t }));
        }
        self.roster(&[]);
        self.match_state();
        self.sabihin_laban();
    }
    pub(super) fn step_laban(&mut self) {
        let dt = DT;
        for id in 0..MAX_PLAYERS {
            let Some(p) = &mut self.players[id] else { continue };
            // kusang gumagaling kapag matagal nang hindi tinatamaan
            if p.alive && p.hp < 100.0 && self.tick > p.masakit + ticks(5.0) {
                p.hp = (p.hp + 28.0 * dt).min(100.0);
            }
            // ang bumaril ay hindi na protektado
            if p.alive && p.fired > 0.0 && p.fired as u32 + 2 > self.tick { p.shield = 0 }
            if !p.alive && self.laban.laro != Laro::Bomba && p.balik.is_some_and(|t| self.tick >= t) {
                self.isalang(id);
            }
        }
        match self.laban.laro {
            Laro::Abc => self.step_abc(),
            Laro::Bomba => self.step_bomb(),
            Laro::Salakay => self.step_salakay(),
            _ => {}
        }
        if self.tick % 30 == 0 {
            self.utos();
            self.sabihin_laban();
        }
        if self.phase != Phase::Playing || matches!(self.laban.laro, Laro::Bomba | Laro::Salakay) { return }
        let goal = self.laban.laro.goal();
        let over = self.tick >= self.laban.end;
        if self.laban.laro == Laro::Ffa {
            let top = self.players.iter().flatten().max_by_key(|p| (p.kills, u16::MAX - p.deaths)).map(|p| (p.kills, p.squad));
            if let Some((k, s)) = top && (k >= goal || over) { self.tapos(Some(s)) }
        } else {
            let [a, b] = self.laban.score;
            if a >= goal || b >= goal || over { self.tapos(match a.cmp(&b) { std::cmp::Ordering::Greater => Some(0), std::cmp::Ordering::Less => Some(1), _ => None }) }
        }
    }
    fn step_abc(&mut self) {
        let points = self.arena().points;
        for (i, at) in points.into_iter().enumerate() {
            let mut n = [0; 2];
            for p in self.players.iter().flatten().filter(|p| p.alive && flat(p.sim.pos, at) < POINT_R && (p.sim.pos.y - at.y).abs() < 4.0) { n[p.squad as usize & 1] += 1 }
            let k = &mut self.lihim.k[i];
            let q = &mut self.laban.points[i];
            let old = (*q, (*k * 100.0) as u8);
            match n {
                [0, 0] => *k = (*k - DT * 0.10).max(0.0),
                [a, b] if a > 0 && b > 0 => {}
                _ => {
                    let t = (n[1] > 0) as u8;
                    let speed = DT / 6.0 * (1.0 + 0.45 * (n[t as usize].min(4) - 1) as f32);
                    if q.owner == Some(t) {
                        *k = (*k - speed).max(0.0);
                    } else if q.by != Some(t) && *k > 0.0 {
                        *k = (*k - speed * 2.0).max(0.0);
                    } else {
                        q.by = Some(t);
                        *k += speed;
                        if *k >= 1.0 { (*k, q.owner, q.by) = (0.0, Some(t), None) }
                    }
                }
            }
            if *k == 0.0 { q.by = None }
            q.k = (*k * 100.0) as u8;
            if q.owner != old.0.owner || q.by != old.0.by { self.sabihin_laban() }
        }
        if self.tick % 60 == 0 {
            for q in self.laban.points { if let Some(t) = q.owner { self.laban.score[t as usize & 1] += 1 } }
        }
    }
    /// Nakahawak sa USE at hindi gumagalaw.
    fn hawak(p: &Player) -> bool {
        let busy = btn::FIRE | btn::JUMP | btn::FWD | btn::BACK | btn::LEFT | btn::RIGHT;
        p.alive && p.held & btn::USE != 0 && p.held & busy == 0 && p.sim.grounded && p.sim.mode == Mode::Walk && p.sim.vault.is_none()
    }
    fn step_bomb(&mut self) {
        if let Some(t) = self.lihim.next {
            if self.tick >= t {
                let w = self.laban.score.iter().position(|s| *s >= Laro::Bomba.goal());
                if let Some(w) = w { self.tapos(Some(w as u8)) } else { self.bagong_round() }
            }
            return;
        }
        if self.laban.frozen(self.tick as f32) { return }
        let (att, sites) = (self.laban.attack, self.arena().sites);
        let at = unpack_pos(self.laban.bomb.pos);
        let old = self.laban.bomb;
        // dala, pinupulot o itinatanim
        if self.laban.bomb.site.is_none() {
            if let Some(c) = self.laban.bomb.carrier {
                let p = self.players[c as usize].as_ref().filter(|p| p.alive);
                match p {
                    None => { self.laban.bomb.carrier = None }
                    Some(p) => {
                        let pos = p.sim.pos;
                        self.laban.bomb.pos = pack_pos(pos);
                        let site = sites.iter().position(|s| flat(*s, pos) < SITE_R && (s.y - pos.y).abs() < 2.5);
                        if let Some(s) = site.filter(|_| Self::hawak(p)) {
                            self.laban.bomb.user = Some(c);
                            self.lihim.bomb += DT / PLANT;
                            if self.lihim.bomb >= 1.0 {
                                self.lihim.bomb = 0.0;
                                let y = self.world.floor(pos, 0.2, pos.y + 0.3);
                                let boom = self.tick + BOMB_FUSE * TICK_HZ;
                                self.laban.bomb = Pampasabog { carrier: None, pos: pack_pos((pos + look_dir(p.sim.yaw, 0.0) * 0.45).with_y(y)), site: Some(s as u8), boom, user: None, k: 0 };
                                self.laban.end = boom;
                            }
                        } else {
                            (self.laban.bomb.user, self.lihim.bomb) = (None, 0.0);
                        }
                    }
                }
            } else {
                (self.laban.bomb.user, self.lihim.bomb) = (None, 0.0);
                self.laban.bomb.carrier = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.alive && p.squad == att && flat(p.sim.pos, at) < 1.3 && (p.sim.pos.y - at.y).abs() < 1.6)).map(|i| i as u8);
            }
        } else {
            let ok = |i: usize| self.players[i].as_ref().is_some_and(|p| p.squad != att && Self::hawak(p) && flat(p.sim.pos, at) < DEFUSE_R && (p.sim.pos.y - at.y).abs() < 1.6);
            let who = self.laban.bomb.user.map(|u| u as usize).filter(|u| ok(*u)).or_else(|| (0..MAX_PLAYERS).find(|i| ok(*i)));
            if who.map(|w| w as u8) != self.laban.bomb.user { self.lihim.bomb = 0.0 }
            self.laban.bomb.user = who.map(|w| w as u8);
            if who.is_some() { self.lihim.bomb += DT / DEFUSE }
        }
        self.laban.bomb.k = (self.lihim.bomb.min(1.0) * 100.0) as u8;
        let b = self.laban.bomb;
        if (b.carrier, b.site, b.user) != (old.carrier, old.site, old.user) { self.sabihin_laban() }
        let left = |t: u8| self.players.iter().flatten().filter(|p| p.alive && p.squad == t).count();
        let (a, d) = (left(att), left(1 - att));
        let end = if b.site.is_some() && self.lihim.bomb >= 1.0 { Some((1 - att, Dahilan::Defused)) }
            else if b.site.is_some() && self.tick >= b.boom { Some((att, Dahilan::Sumabog)) }
            else if d == 0 { Some((att, Dahilan::Ubos)) }
            else if a == 0 && b.site.is_none() { Some((1 - att, Dahilan::Ubos)) }
            else if b.site.is_none() && self.tick >= self.laban.end { Some((1 - att, Dahilan::Oras)) }
            else { None };
        let Some((win, why)) = end else { return };
        if why == Dahilan::Sumabog {
            self.out.push((To::All, true, ServerMsg::Boom { pos: at + Vec3::Y * 0.4, size: 3.0 }));
            for i in 0..MAX_PLAYERS {
                let Some(d) = self.players[i].as_ref().filter(|p| p.alive).map(|p| p.sim.pos.distance(at)) else { continue };
                if d < 17.0 { self.damage(None, i, 260.0 * (1.0 - d / 17.0), Cause::Bomba, Part::Body, Some(at)); }
            }
        }
        self.laban.score[win as usize] += 1;
        self.lihim.next = Some(self.tick + ticks(6.0));
        if why == Dahilan::Defused { self.laban.bomb.boom = 0 }
        self.out.push((To::All, true, ServerMsg::Round { win, why }));
        self.sabihin_laban();
    }
    pub(super) fn tapos(&mut self, win: Option<u8>) {
        self.phase = Phase::Ended(win);
        self.left = 14.0;
        let players: Vec<_> = self.players.iter().flatten().filter_map(|p| Some(api::MatchPlayer { account_id: p.account?, kills: p.kills as i32, deaths: p.deaths as i32, won: Some(p.squad) == win })).collect();
        if !players.is_empty() { self.results.push(api::MatchResult { address: self.cfg.public.clone(), players }) }
        self.sabihin_laban();
        self.match_state();
        self.roster(&[]);
    }

    // ---- mga bot ----

    /// Sabihin sa bawat bot kung saan pupunta at kung may pipindutin doon.
    fn utos(&mut self) {
        if self.laban.laro == Laro::Salakay { return self.utos_salakay() }
        let mut rng = rand::rng();
        let a = self.arena();
        let (points, sites, free) = (a.points, a.sites, a.free.clone());
        let who: Vec<(u8, Vec3)> = self.players.iter().flatten().filter(|p| p.alive).map(|p| (p.squad, p.sim.pos)).collect();
        let l = self.laban;
        let bomb = unpack_pos(l.bomb.pos);
        // pinakamalapit na bot sa bomba, sa bawat panig
        let near = |t: u8| self.players.iter().enumerate().filter_map(|(i, p)| p.as_ref().filter(|p| p.alive && p.squad == t && p.bot.is_some()).map(|p| (i, flat(p.sim.pos, bomb)))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
        let (na, nd) = (near(l.attack), near(1 - l.attack));
        let site = self.lihim.site;
        for id in 0..MAX_PLAYERS {
            let Some(p) = self.players[id].as_mut().filter(|p| p.alive) else { continue };
            let (at, sq) = (p.sim.pos, p.squad);
            let Some(b) = &mut p.bot else { continue };
            let u = match l.laro {
                Laro::Tdm | Laro::Ffa => {
                    // laging naghahanap ng away
                    if b.utos.is_some_and(|u| flat(u.0, at) > 7.0) && rng.random_bool(0.93) { continue }
                    let foe: Vec<Vec3> = who.iter().filter(|w| w.0 != sq).map(|w| w.1).collect();
                    let to = if !foe.is_empty() && rng.random_bool(0.65) { foe[rng.random_range(0..foe.len())] } else { free[rng.random_range(0..free.len())] };
                    (to, 5.0, false)
                }
                Laro::Abc => {
                    let score = |k: &usize| flat(points[*k], at) + if l.points[*k].owner == Some(sq) && l.points[*k].by.is_none() { 55.0 } else { 0.0 } + ((id + k + l.score[0] as usize / 40) % 3) as f32 * 26.0;
                    let k = (0..3).min_by(|a, b| score(a).total_cmp(&score(b))).unwrap();
                    (points[k], POINT_R * 0.7, false)
                }
                _ if sq == l.attack => match (l.bomb.site, l.bomb.carrier) {
                    (Some(_), _) => (bomb, 9.0, false),
                    (_, Some(c)) if c as usize == id => (sites[site], 1.6, true),
                    (None, None) if na == Some(id) => (bomb, 0.5, false),
                    _ => (sites[site], 8.0, false),
                },
                _ => match l.bomb.site {
                    Some(_) if nd == Some(id) => (bomb, 1.2, true),
                    Some(_) => (bomb, 7.0, false),
                    None => (sites[id / 2 % 2], 8.0, false),
                },
            };
            b.utos = Some(u);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn laro(laro: Laro, arena: u8, fill: usize) -> Game {
        let mut g = Game::new(Config { fill, lobby: 0.5, laro, arena, seats: 16, ..Default::default() });
        g.fill_bots();
        g
    }
    /// Bawat simula, punto at site ay nararating mula sa isa't isa, at walang nakasara sa loob ng gamit.
    #[test]
    fn every_place_can_be_reached() {
        let w = World::isla();
        let mut nav = Nav::new(&w);
        let mut bad = 0;
        for a in &w.arenas {
            let goals = a.points.iter().chain(&a.sites).copied().collect::<Vec<_>>();
            for (n, from) in a.spawns.iter().flatten().chain(&a.free).chain(&goals).enumerate() {
                if w.overlaps(*from + Vec3::new(-0.38, 0.5, -0.38), *from + Vec3::new(0.38, 1.7, 0.38)) { println!("{}: nakasara #{n} {:?}", a.name, *from - Vec3::new(a.mid.x, 0.0, a.mid.y)); bad += 1; continue }
                for (k, g) in goals.iter().enumerate().filter(|g| flat(*g.1, *from) > 1.5) {
                    // lakad gaya ng bot: malawak na ruta, tapos pinong ruta
                    let mut at = *from;
                    let mut ok = false;
                    for _ in 0..14 {
                        let mut r = nav.route(&w, at, *g);
                        while r.len() > 1 && flat(*r.last().unwrap(), at) < 14.0 { r.pop(); }
                        let p = nav.local(&w, at, *r.last().unwrap());
                        let Some(q) = p.first() else { break };
                        at = *q;
                        if flat(at, *g) < 1.5 { ok = true; break }
                    }
                    if !ok { println!("{}: #{n} {:.1?} hindi makarating sa {k}, hanggang {:.1?}", a.name, *from - Vec3::new(a.mid.x, 0.0, a.mid.y), at - Vec3::new(a.mid.x, 0.0, a.mid.y)); bad += 1; }
                }
            }
        }
        assert_eq!(bad, 0);
    }
    #[test]
    fn bots_finish_every_mode_on_every_map() {
        let mut taken = 0;
        for m in [Laro::Tdm, Laro::Ffa, Laro::Abc, Laro::Bomba] {
            for a in 0..4 {
                let mut g = laro(m, a, 12);
                let (mut win, mut rounds, mut kills, mut worst, mut boxed) = (None, vec![], 0, 0f32, 0);
                let mut held = [0; 3];
                let mut last = [Vec3::ZERO; MAX_PLAYERS];
                let mut idle = 0;
                for t in 0..60 * 60 * 22 {
                    let s = std::time::Instant::now();
                    g.step();
                    worst = worst.max(s.elapsed().as_secs_f32() * 1000.0);
                    for (_, _, x) in g.out.drain(..) {
                        match x {
                            ServerMsg::Kill { cause, .. } => { kills += 1; boxed += (cause == Cause::Zone) as i32 }
                            ServerMsg::Round { win, why } => rounds.push((win, why)),
                            ServerMsg::Match { phase: Phase::Ended(w), .. } => win = Some((w, t / 60)),
                            ServerMsg::Wasak { .. } | ServerMsg::Sira { .. } | ServerMsg::Down { .. } => panic!("bawal sa mode na ito"),
                            _ => {}
                        }
                    }
                    for (i, p) in g.laban.points.iter().enumerate() { held[i] |= p.owner.map_or(0, |o| 1 << o) }
                    if t % 600 == 0 {
                        for (i, p) in g.players.iter().enumerate() {
                            if let Some(p) = p.as_ref().filter(|p| p.alive) { if last[i].distance(p.sim.pos) < 1.0 { idle += 1; } last[i] = p.sim.pos }
                        }
                    }
                    if win.is_some() { break }
                }
                println!("{m:?} {}: panalo {win:?} score {:?} kills {kills} sa labas {boxed} rounds {rounds:?} hawak {held:?} tambay {idle} pinakamabagal {worst:.1} ms", g.world.arenas[a as usize].name, g.laban.score);
                assert!(win.is_some() && kills > 8, "{m:?} {a}");
                assert!(boxed * 5 < kills, "{m:?} {a}: marami ang namatay sa labas");
                taken += held.iter().filter(|h| **h > 0).count();
            }
        }
        // labindalawang punto sa apat na mapa
        assert!(taken > 6, "{taken} lang ang naagaw");
    }

    /// Dalawang tao sa magkabilang panig, walang bot.
    fn dalawa(m: Laro) -> Game {
        let mut g = laro(m, 1, 0);
        g.join(1, None);
        g.join(2, None);
        for _ in 0..60 * 7 { g.step(); g.out.clear() }
        assert_eq!(g.phase, Phase::Playing);
        assert_ne!(g.players[0].as_ref().unwrap().squad, g.players[1].as_ref().unwrap().squad);
        g
    }
    fn tayo(g: &mut Game, id: usize, at: Vec3) {
        let y = g.world.height(at.x, at.z);
        let s = &mut g.players[id].as_mut().unwrap().sim;
        (s.pos, s.vel) = (at.with_y(y + 0.02), Vec3::ZERO);
    }
    fn lakad(g: &mut Game, id: usize, buttons: u16, secs: f32) -> Vec<ServerMsg> {
        let mut out = vec![];
        for _ in 0..(secs * 60.0) as u32 {
            let p = g.players[id].as_mut().unwrap();
            let i = Input { seq: p.last_seq + 1, buttons, slot: 255, ..Default::default() };
            p.queue.push_back(i);
            g.step();
            out.extend(g.out.drain(..).map(|m| m.2));
        }
        out
    }
    fn won(m: &[ServerMsg]) -> Option<(u8, Dahilan)> {
        m.iter().find_map(|m| if let ServerMsg::Round { win, why } = m { Some((*win, *why)) } else { None })
    }
    #[test]
    fn bomb_is_planted_defused_and_explodes() {
        let mut g = dalawa(Laro::Bomba);
        for round in 0..4 {
            let att = g.players.iter().position(|p| p.as_ref().is_some_and(|p| p.squad == g.laban.attack)).unwrap();
            let def = 1 - att;
            assert_eq!(g.laban.bomb.carrier, Some(att as u8));
            let site = g.arena().sites[round % 2];
            // hindi puwedeng magtanim sa labas ng site
            tayo(&mut g, att, site + Vec3::new(0.0, 0.0, SITE_R + 3.0));
            lakad(&mut g, att, btn::USE, 5.0);
            assert_eq!(g.laban.bomb.site, None);
            tayo(&mut g, att, site);
            lakad(&mut g, att, btn::USE, PLANT + 0.3);
            assert_eq!(g.laban.bomb.site, Some((round % 2) as u8));
            let at = unpack_pos(g.laban.bomb.pos);
            if round % 2 == 0 {
                tayo(&mut g, def, at);
                lakad(&mut g, def, btn::USE, DEFUSE - 1.0);
                lakad(&mut g, def, 0, 0.2);
                assert_eq!(g.laban.bomb.k, 0, "dapat umulit kapag binitawan");
                let m = lakad(&mut g, def, btn::USE, DEFUSE + 0.3);
                assert_eq!(won(&m), Some((1 - g.laban.attack, Dahilan::Defused)));
            } else {
                let far = g.arena().spawns[0][0];
                tayo(&mut g, att, far);
                tayo(&mut g, def, at + Vec3::X * 2.0);
                let m = lakad(&mut g, def, 0, BOMB_FUSE as f32 + 0.2);
                assert_eq!(won(&m), Some((g.laban.attack, Dahilan::Sumabog)));
            }
            let n = g.laban.round;
            for _ in 0..60 * 12 { g.step(); g.out.clear() }
            assert_eq!(g.laban.round, n + 1);
            assert!(g.players.iter().flatten().all(|p| p.alive && p.hp == 100.0));
        }
        // nagpalit na ng panig matapos ang ikaapat na round
        assert_eq!((g.laban.score.iter().sum::<u16>(), g.laban.round), (4, 5));
    }
    #[test]
    fn dead_players_come_back_and_points_change_hands() {
        let mut g = dalawa(Laro::Abc);
        let t = [0, 1].map(|i| g.players[i].as_ref().unwrap().squad);
        let far = g.arena().spawns[1][0];
        let b = g.arena().points[1];
        tayo(&mut g, 1, far);
        tayo(&mut g, 0, b);
        lakad(&mut g, 0, 0, 6.3);
        assert_eq!(g.laban.points[1].owner, Some(t[0]));
        // pareho silang naroon: walang gumagalaw
        tayo(&mut g, 1, b + Vec3::X * 3.0);
        lakad(&mut g, 0, 0, 8.0);
        assert_eq!((g.laban.points[1].owner, g.laban.points[1].k), (Some(t[0]), 0));
        assert!(g.laban.score[t[0] as usize] >= 7);
        // protektado sa simula ng buhay; pagkatapos ay tinatablan, at bumabalik
        assert!(g.damage(Some(1), 0, 500.0, Cause::Gun(WeaponId::Ar4), Part::Body, None));
        assert!(!g.players[0].as_ref().unwrap().alive && !g.players[0].as_ref().unwrap().sim.down);
        assert!(g.loot.iter().flatten().count() == 0);
        lakad(&mut g, 1, 0, 6.2);
        assert_eq!(g.laban.points[1].owner, Some(t[1]));
        let p = g.players[0].as_ref().unwrap();
        assert!(p.alive && p.hp == 100.0 && p.deaths == 1 && p.sim.slots[0].is_some());
        assert_eq!(g.players[1].as_ref().unwrap().kills, 1);
        g.players[0].as_mut().unwrap().shield = g.tick + 60;
        assert!(!g.damage(Some(1), 0, 500.0, Cause::Gun(WeaponId::Ar4), Part::Body, None));
    }
    #[test]
    fn buildings_stay_whole_outside_battle_royale_and_teams_stay_even() {
        let mut g = laro(Laro::Tdm, 0, 10);
        g.join(7, None);
        for _ in 0..120 { g.step() }
        let n = |g: &Game, t: u8| g.players.iter().flatten().filter(|p| p.squad == t).count();
        assert_eq!((n(&g, 0), n(&g, 1)), (5, 5));
        // may sumali at umalis sa gitna ng laban
        g.join(8, None);
        g.join(9, None);
        assert_eq!((n(&g, 0), n(&g, 1)), (5, 5));
        g.leave(8);
        assert_eq!(n(&g, 0) + n(&g, 1), 10);
        assert!(n(&g, 0).abs_diff(n(&g, 1)) < 3);
        let me = g.players.iter().position(|p| p.as_ref().is_some_and(|p| p.client == Some(9))).unwrap();
        let old = g.players[me].as_ref().unwrap().squad;
        g.lipat_panig(me);
        assert_eq!(g.players[me].as_ref().unwrap().squad, 1 - old);
        for k in 0..g.world.gusali.len() {
            let c = (g.world.gusali[k].min + g.world.gusali[k].max) * 0.5;
            if g.arena().mid.distance(Vec2::new(c.x, c.z)) < 60.0 { g.explode(me, c, WeaponId::C4) }
        }
        assert!((0..g.world.gusali.len()).all(|k| !g.world.may_butas(k)));
    }
}
