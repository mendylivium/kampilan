//! Isang tick ng isang player. Kailangang pare-pareho ang resulta sa client at server,
//! kaya walang orasan, random device o global state dito.
use crate::*;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub mod btn {
    pub const FWD: u16 = 1;
    pub const BACK: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const JUMP: u16 = 16;
    pub const CROUCH: u16 = 32;
    pub const SPRINT: u16 = 64;
    pub const FIRE: u16 = 128;
    pub const AIM: u16 = 256;
    pub const RELOAD: u16 = 512;
    pub const PRONE: u16 = 1024;
    /// Hawak ang F: buhayin ang nakadown na kakampi.
    pub const USE: u16 = 2048;
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub seq: u32,
    pub buttons: u16,
    /// 0-4 kung may gustong slot, 10/11 = bandage/medkit, 255 kung wala.
    pub slot: u8,
    pub yaw: f32,
    pub pitch: f32,
    /// Server tick na nakikita ng player sa ibang tao (para sa lag compensation).
    pub view_tick: f32,
}
impl Input {
    pub fn has(&self, b: u16) -> bool {
        self.buttons & b != 0
    }
}

/// Mas payat kaysa sa balikat para maginhawang makadaan sa pinto.
pub const RADIUS: f32 = 0.27;
pub const STAND_H: f32 = 1.8;
pub const CROUCH_H: f32 = 1.25;
pub const PRONE_H: f32 = 0.55;
/// Kailangang espasyo habang lumulusot sa bintana.
/// Segundo ng bwelo bago mabitawan ang granada.
pub const WINDUP: f32 = 0.30;
/// Turret ng tanke: pinakamabilis na ikot (radians bawat segundo) at gaano kabilis itong bumibilis o humihinto.
pub const TURRET_V: f32 = 0.90;
const TURRET_A: f32 = 2.6;
/// Ganoon din sa taas-baba ng kanyon.
const ANGAT: (f32, f32) = (0.50, 2.0);
/// Pinakamababa at pinakamataas na angat ng kanyon sa katawan.
pub const TAAS: (f32, f32) = (-0.14, 0.36);
/// Mabigat na bagay na humahabol sa `gap`: dahan-dahan ang simula, at nagpepreno bago dumating.
fn bigat(v: f32, gap: f32, top: f32, acc: f32) -> f32 {
    let want = (gap.signum() * (2.0 * acc * 0.8 * gap.abs()).sqrt()).clamp(-top, top);
    let want = if gap.abs() < 0.03 { want.clamp(-12.0 * gap.abs(), 12.0 * gap.abs()) } else { want };
    v + (want - v).clamp(-acc * DT, acc * DT)
}
const TUCK_H: f32 = 0.78;
/// Pinakamababa at pinakamataas na naaakyat ng Space mula sa tinatapakan.
const VAULT: (f32, f32) = (0.46, 1.75);
pub const RUN: f32 = 5.0;
pub const SPRINT: f32 = 1.42;
pub const STEP_UP: f32 = 0.45;
const GRAVITY: f32 = 17.0;
const JUMP_V: f32 = 5.9;
/// Taas ng eroplano at bilis nito.
pub const PLANE_Y: f32 = 330.0;
pub const PLANE_V: f32 = 62.0;
/// Taas mula sa lupa kung saan kusang bumubukas ang parachute.
pub const AUTO_CHUTE: f32 = 75.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Plane,
    Fall,
    Chute,
    Walk,
    /// Nakasakay sa jeepney o tricycle.
    Ride,
}

/// Pag-akyat o paglusot: mula, hanggang, taas ng sagabal, at bahaging tapos na (0-1).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Vault {
    pub from: Vec3,
    pub to: Vec3,
    pub top: f32,
    pub t: f32,
    /// Lumampas sa kabila, hindi tumungtong.
    pub over: bool,
    /// Usog patagilid papunta sa gitna ng bintana habang umaakyat.
    pub side: Vec3,
}
impl Vault {
    pub fn secs(&self) -> f32 {
        0.62 + 0.34 * (self.top - self.from.y - VAULT.0).max(0.0)
    }
    /// Paakyat muna, tapos pasulong, tapos pababa sa tutuntungan.
    fn at(&self, t: f32) -> Vec3 {
        let s = |a: f32, b: f32| {
            let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        // hawak muna sa gilid, saka hatak pataas, lusot, at baba
        let base = self.from + self.side * s(0.06, 0.46);
        let flat = base + (self.to - self.from - self.side) * s(0.40, 0.94);
        let up = self.from.y + (self.top - self.from.y) * s(0.10, 0.50);
        flat.with_y(up + (self.to.y - self.top) * s(0.76, 1.0))
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PlayerSim {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub crouch: f32,
    pub prone: f32,
    pub vault: Option<Vault>,
    pub seat: Option<Seat>,
    /// Ang minamanehong sasakyan; driver lang ang mayroon nito.
    pub car: Option<Car>,
    pub aim: f32,
    pub sprint: f32,
    pub grounded: bool,
    pub mode: Mode,
    /// Nakadown: gumagapang lang hanggang buhayin ng kakampi.
    pub down: bool,
    /// 0-1 mahabang baril, 2 pistola, 3 bolo, 4 ibinabato
    pub slots: [Option<WeaponId>; 5],
    pub slot: u8,
    /// Laman ng magasin ng slot 0-2.
    pub mag: [u16; 3],
    pub pool: [u16; 7],
    pub frags: u8,
    pub smokes: u8,
    pub molos: u8,
    pub c4s: u8,
    pub trips: u8,
    /// Ilang C4 niya ang nakalagay na at naghihintay ng remote; at kung nakapindot ang right click.
    pub c4_on: u8,
    pub kanan: bool,
    pub heals: [u8; 2],
    /// (antas, natitirang tibay)
    pub vest: (u8, u16),
    pub helmet: (u8, u16),
    pub cooldown: f32,
    pub reload: f32,
    /// Natitirang segundo ng paggagamot at kung alin.
    pub heal: f32,
    pub heal_kind: u8,
    pub trigger: bool,
    pub jump_held: bool,
    pub bloom: f32,
    /// Angat ng tutok dahil sa putok: pataas, patagilid (radians).
    pub punch: [f32; 2],
    /// Bahagi ng sipa na nakontra ng player sa tick na ito; naililipat sa mismong tingin niya.
    pub give: f32,
    pub streak: f32,
    pub shots: u32,
    /// Bwelo ng ibinabato: 0 wala, 1 handa nang bitawan.
    pub wind: f32,
    /// Dalang FPV drone, at ang pinalilipad ngayon.
    pub drones: u8,
    pub drone: Option<Drone>,
    /// Bala sa sinturon ng machine gun na hawak sa tanke; None kung wala sa machine gun.
    pub mount: Option<u16>,
}

#[derive(Clone, Copy, Debug)]
pub enum SimEvent {
    Fire { weapon: WeaponId, origin: Vec3, dir: Vec3, pellet: u8 },
    /// Hinugot ang pin at bumubwelo.
    Windup,
    Throw { weapon: WeaponId, origin: Vec3, vel: Vec3 },
    /// Naglagay ng trip bomb: ang bomba, ang dulo ng alambre, at ang tayo ng kinakabitan.
    Lagay { a: Vec3, b: Vec3, n: Vec3 },
    /// Pinindot ang remote ng C4.
    Pasabog,
    DryFire,
    Reload,
    Draw,
    Jump,
    Vault,
    Land(f32),
    Exit,
    Chute,
    HealStart(u8),
    Healed(u8),
    Splash,
    Horn,
    /// Binomba ng driver ang silinyador (jeep lang).
    Rev,
    /// Pumutok ang FPV drone dito.
    Sabog(Vec3),
    /// Binitawan o nawalan ng kontak ang drone: babagsak ito.
    Bitaw,
    /// Bumagsak ang pala ng backhoe dito.
    Dig(Vec3),
    /// Nabali o nagiba ng minamaneho ang puno o kubong ito.
    Sira(u16),
    /// Bumangga ang minamaneho (m/s).
    Crash(f32),
    /// Nakontra ang sipa: itaas nang ganito ang tingin ng player.
    Give(f32),
}

pub fn look_dir(yaw: f32, pitch: f32) -> Vec3 {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    Vec3::new(-sy * cp, sp, -cy * cp)
}

fn hash(mut x: u32) -> f32 {
    x = x.wrapping_add(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

impl PlayerSim {
    pub fn spawn(pos: Vec3, vel: Vec3, mode: Mode) -> Self {
        PlayerSim {
            pos, vel, yaw: (-vel.x).atan2(-vel.z), pitch: 0.0, crouch: 0.0, prone: 0.0, vault: None, seat: None, car: None, aim: 0.0, sprint: 0.0, grounded: mode == Mode::Walk, mode, down: false, slots: [None, None, None, Some(WeaponId::Bolo), None],
            slot: 3, mag: [0; 3], pool: [0; 7], frags: 0, smokes: 0, molos: 0, c4s: 0, trips: 0, c4_on: 0, kanan: false, heals: [0; 2], vest: (0, 0), helmet: (0, 0), cooldown: 0.4, reload: 0.0, heal: 0.0, heal_kind: 0, trigger: true, jump_held: true,
            bloom: 0.0, punch: [0.0; 2], give: 0.0, streak: 0.0, shots: 0, wind: 0.0, drones: 0, drone: None, mount: None,
        }
    }

    pub fn weapon(&self) -> WeaponId {
        if self.mount.is_some() {
            return WeaponId::Kal50;
        }
        self.slots[(self.slot as usize).min(4)].unwrap_or(WeaponId::Bolo)
    }
    /// Bala sa magasin at sa bag ng hawak na baril.
    pub fn rounds(&self) -> Option<(u16, u16)> {
        if let Some(n) = self.mount {
            return Some((n, u16::MAX));
        }
        let a = self.weapon().stats().ammo?;
        Some((self.mag[self.slot as usize], self.pool[a as usize]))
    }
    pub fn height(&self) -> f32 {
        height(self.crouch, self.prone)
    }
    pub fn eye(&self) -> Vec3 {
        // nakasabit sa jeep: nakaangat ang ulo para makita ang ibabaw ng bubong
        let up = if self.seat.is_some_and(|s| s.seat >= HANG) { 0.34 } else { 0.0 };
        // nakadown: nakasalampak, kaya mas mataas ang ulo kaysa sa nakadapa
        let up = if self.down { 0.24 * self.prone } else { up };
        self.pos + Vec3::Y * (self.height() - 0.16 + 0.04 * self.prone + up)
    }
    /// Kabuuang spread sa degrees; ito rin ang laki ng crosshair.
    pub fn spread_deg(&self) -> f32 {
        let s = self.weapon().stats();
        let speed = Vec3::new(self.vel.x, 0.0, self.vel.z).length();
        let base = s.spread[0] * (1.0 - 0.3 * self.crouch) * (1.0 - 0.35 * self.prone);
        let mut v = base + s.spread[1] * (speed / RUN).min(1.3);
        if !self.grounded {
            v += 3.0;
        }
        v * (1.0 + (s.aim_spread_mult - 1.0) * self.aim) + self.bloom * (1.0 - 0.55 * self.aim)
    }

    // ---- imbentaryo (server lang ang tumatawag) ----

    /// Mga ibinabato at bilang ng bawat isa.
    /// Pinanggagalingan at bilis ng granadang ibabato ngayon. Kasama ang takbo at talon ng nagbabato:
    /// mas malayo ang abot kapag tumalon o tumatakbo pasulong.
    pub fn hagis(&self) -> (Vec3, Vec3) {
        let dir = (look_dir(self.yaw, self.pitch) + Vec3::Y * 0.12).normalize();
        let up = if self.grounded { 0.0 } else { self.vel.y.clamp(-1.0, 6.0) * 0.75 };
        (self.eye() + dir * 0.3, dir * if self.weapon() == WeaponId::C4 { DIKIT_V } else { THROW_V } + Vec3::new(self.vel.x * 0.6, up, self.vel.z * 0.6))
    }
    pub fn throws(&self) -> [(WeaponId, u8); 6] {
        [(WeaponId::Frag, self.frags), (WeaponId::C4, self.c4s), (WeaponId::Remote, self.c4_on), (WeaponId::Trip, self.trips), (WeaponId::Molotov, self.molos), (WeaponId::Smoke, self.smokes)]
    }
    /// Ayusin ang slot ng ibinabato ayon sa dala.
    pub fn sort_throw(&mut self) {
        // manatili sa hawak kung mayroon pa; kung wala, ang una sa listahan
        let have = self.throws();
        // naubos ang C4 pero may nakalagay pa: remote ang susunod sa kamay
        if self.slots[4] == Some(WeaponId::C4) && self.c4s == 0 && self.c4_on > 0 {
            self.slots[4] = Some(WeaponId::Remote);
        }
        self.slots[4] = have.iter().find(|t| Some(t.0) == self.slots[4] && t.1 > 0).or(have.iter().find(|t| t.1 > 0)).map(|t| t.0);
        if self.slots[self.slot as usize].is_none() {
            self.slot = self.best();
            self.cooldown = self.weapon().stats().draw;
        }
    }
    pub fn best(&self) -> u8 {
        (0..4).find(|i| self.slots[*i].is_some()).unwrap_or(3) as u8
    }
    /// Gaano karami ang makukuha pa nito, at kung saang slot (para sa baril).
    pub fn room(&self, i: Item, n: u16) -> u16 {
        match i {
            Item::Gun(_) => 1,
            Item::Ammo(a) => n.min(a.max().saturating_sub(self.pool[a as usize])),
            Item::Vest(l) => (l > self.vest.0 || (l == self.vest.0 && n > self.vest.1)) as u16,
            Item::Helmet(l) => (l > self.helmet.0 || (l == self.helmet.0 && n > self.helmet.1)) as u16,
            Item::Bandage => n.min((MAX_BANDAGE - self.heals[0].min(MAX_BANDAGE)) as u16),
            Item::Medkit => n.min((MAX_MEDKIT - self.heals[1].min(MAX_MEDKIT)) as u16),
            Item::Frag => n.min((MAX_THROW - self.frags.min(MAX_THROW)) as u16),
            Item::Smoke => n.min((MAX_THROW - self.smokes.min(MAX_THROW)) as u16),
            Item::Molotov => n.min((MAX_THROW - self.molos.min(MAX_THROW)) as u16),
            Item::C4 => n.min((MAX_BOMBA - self.c4s.min(MAX_BOMBA)) as u16),
            Item::Trip => n.min((MAX_BOMBA - self.trips.min(MAX_BOMBA)) as u16),
            Item::Drone => n.min((MAX_DRONE - self.drones.min(MAX_DRONE)) as u16),
        }
    }
    /// Dapat bang kusang pulutin? Hindi kailanman pinapalitan ang hawak na baril.
    pub fn wants(&self, i: Item, n: u16) -> bool {
        if self.room(i, n) == 0 {
            return false;
        }
        match i {
            Item::Gun(w) if w.class() == 2 => self.slots[2].is_none(),
            // patalim: ikaw ang pipili
            Item::Gun(w) if w.melee() || w == WeaponId::Mortar => false,
            Item::Gun(w) => (self.slots[0].is_none() || self.slots[1].is_none()) && !self.slots.contains(&Some(w)),
            // bala lang ng dala mong baril
            Item::Ammo(a) => self.slots.iter().flatten().any(|w| w.stats().ammo == Some(a)),
            Item::Vest(l) => l > self.vest.0 || n > self.vest.1 + VEST[l as usize].1 / 4,
            Item::Helmet(l) => l > self.helmet.0 || n > self.helmet.1 + HELMET[l as usize].1 / 4,
            _ => true,
        }
    }
    /// Kunin ang gamit. Ibinabalik ang mga iniwan sa lupa.
    pub fn take(&mut self, i: Item, n: u16) -> Vec<(Item, u16)> {
        let mut left = vec![];
        let k = self.room(i, n);
        match i {
            Item::Gun(w) => {
                let s = if w.class() == 2 {
                    2
                } else if w.melee() {
                    3
                } else if self.slots[0].is_none() {
                    0
                } else if self.slots[1].is_none() {
                    1
                } else {
                    (self.slot as usize).min(1)
                };
                if let Some(old) = self.slots[s] {
                    left.push((Item::Gun(old), self.mag.get(s).copied().unwrap_or(0)));
                }
                self.slots[s] = Some(w);
                if s < 3 {
                    self.mag[s] = n.min(w.stats().mag);
                }
                if self.slot >= 3 && s < 3 || self.slot as usize == s {
                    self.slot = s as u8;
                    self.draw();
                }
                return left;
            }
            Item::Ammo(a) => self.pool[a as usize] += k,
            Item::Vest(l) if k > 0 => {
                if self.vest.0 > 0 && self.vest.1 > 0 {
                    left.push((Item::Vest(self.vest.0), self.vest.1));
                }
                self.vest = (l, n);
                return left;
            }
            Item::Helmet(l) if k > 0 => {
                if self.helmet.0 > 0 && self.helmet.1 > 0 {
                    left.push((Item::Helmet(self.helmet.0), self.helmet.1));
                }
                self.helmet = (l, n);
                return left;
            }
            Item::Bandage => self.heals[0] += k as u8,
            Item::Medkit => self.heals[1] += k as u8,
            Item::Frag => self.frags += k as u8,
            Item::Smoke => self.smokes += k as u8,
            Item::Molotov => self.molos += k as u8,
            Item::C4 => self.c4s += k as u8,
            Item::Trip => self.trips += k as u8,
            Item::Drone => self.drones += k as u8,
            _ => {}
        }
        self.sort_throw();
        if n > k {
            left.push((i, n - k));
        }
        left
    }
    fn draw(&mut self) {
        self.wind = 0.0;
        self.reload = 0.0;
        self.heal = 0.0;
        self.aim = 0.0;
        self.bloom = 0.0;
        self.trigger = true;
        self.cooldown = self.weapon().stats().draw;
    }
    /// Lahat ng dala, para sa kahon na maiiwan kapag namatay.
    pub fn spill(&self) -> Vec<(Item, u16)> {
        let mut v = vec![];
        for s in 0..3 {
            if let Some(w) = self.slots[s] {
                v.push((Item::Gun(w), self.mag[s]));
            }
        }
        for a in Ammo::ALL {
            v.push((Item::Ammo(a), self.pool[a as usize]));
        }
        v.push((Item::Vest(self.vest.0), if self.vest.0 > 0 { self.vest.1 } else { 0 }));
        v.push((Item::Helmet(self.helmet.0), if self.helmet.0 > 0 { self.helmet.1 } else { 0 }));
        v.push((Item::Bandage, self.heals[0] as u16));
        v.push((Item::Medkit, self.heals[1] as u16));
        v.push((Item::Frag, self.frags as u16));
        v.push((Item::Smoke, self.smokes as u16));
        v.push((Item::Molotov, self.molos as u16));
        v.push((Item::C4, self.c4s as u16));
        v.push((Item::Trip, self.trips as u16));
        v.push((Item::Drone, self.drones as u16));
        if self.slots[3] == Some(WeaponId::Balisong) {
            v.push((Item::Gun(WeaponId::Balisong), 0));
        }
        v.retain(|(i, n)| *n > 0 || matches!(i, Item::Gun(_)));
        v
    }

    // ---- galaw ----

    /// Babagsak: walang magagawa kundi gumapang.
    pub fn fall_down(&mut self) {
        self.down = true;
        self.mount = None;
        self.wind = 0.0;
        (self.aim, self.sprint, self.reload, self.heal, self.streak, self.punch, self.give) = (0.0, 0.0, 0.0, 0.0, 0.0, [0.0; 2], 0.0);
    }
    /// Nasa drone ang isip ng piloto: nakaluhod lang ang katawan.
    fn flying(&mut self, mut d: Drone, i: &Input, w: &World, ev: &mut Vec<SimEvent>) {
        let still = Input { buttons: btn::CROUCH, slot: 255, ..*i };
        self.movement(&still, w, false, ev);
        self.cooldown = 0.4;
        let armed = d.t > SUOT + 0.4;
        let hit = d.step(i, self.eye(), w);
        self.drone = Some(d);
        if matches!(hit, Tama::Bangga(_)) || armed && i.has(btn::FIRE) && !self.trigger {
            ev.push(SimEvent::Sabog(d.pos));
        } else if d.dead || i.has(btn::USE) && armed {
            ev.push(SimEvent::Bitaw);
        }
        self.trigger = i.has(btn::FIRE);
    }
    /// Machine gun ng tanke: walang ubos ang bala pero kailangang palitan ang sinturon.
    fn gunning(&mut self, i: &Input, ev: &mut Vec<SimEvent>) {
        let st = WeaponId::Kal50.stats();
        let n = self.mount.unwrap_or(0);
        self.pitch = self.pitch.clamp(-0.42, 1.0);
        self.cooldown = (self.cooldown - DT).max(0.0);
        self.bloom = (self.bloom - DT * 5.0).max(0.0);
        self.streak = (self.streak - DT * 9.0).max(0.0);
        let fire = i.has(btn::FIRE) && n > 0 && self.reload == 0.0;
        if !fire {
            self.punch = self.punch.map(|p| p * (-7.5 * DT).exp());
        }
        let aim = i.has(btn::AIM) && self.reload == 0.0;
        self.aim = (self.aim + if aim { DT / 0.20 } else { -DT / 0.14 }).clamp(0.0, 1.0);
        if self.reload > 0.0 {
            self.reload = (self.reload - DT).max(0.0);
            if self.reload == 0.0 {
                self.mount = Some(st.mag);
            }
        } else if self.cooldown == 0.0 && (n == 0 || n < st.mag && i.has(btn::RELOAD)) {
            self.reload = st.reload;
            ev.push(SimEvent::Reload);
        } else if fire && self.cooldown == 0.0 {
            self.mount = Some(n - 1);
            self.cooldown = 60.0 / st.rpm;
            self.shots = self.shots.wrapping_add(1);
            let k = self.shots.wrapping_mul(32);
            let (a, m) = (hash(k) * std::f32::consts::TAU, hash(k + 1).sqrt() * self.spread_deg().to_radians());
            let (yaw, pitch) = (self.yaw + self.punch[1] + a.cos() * m, self.pitch + self.punch[0] + WeaponId::Kal50.zeroed() + a.sin() * m);
            ev.push(SimEvent::Fire { weapon: WeaponId::Kal50, origin: self.eye(), dir: look_dir(yaw, pitch), pellet: 0 });
            self.bloom = (self.bloom + st.spread[2]).min(st.spread[3]);
            let luck = hash(k + 31) - 0.5;
            self.punch[0] = (self.punch[0] + (st.recoil.0 * (1.0 + luck * 0.5)).to_radians()).min(0.035);
            self.punch[1] = (self.punch[1] + (st.recoil.1 * luck * 2.0).to_radians()).clamp(-0.03, 0.03);
            self.streak += 1.0;
        }
        self.trigger = i.has(btn::FIRE);
    }
    pub fn step(&mut self, i: &Input, w: &World, ev: &mut Vec<SimEvent>) {
        if let Some(d) = self.drone {
            return self.flying(d, i, w, ev);
        }
        let crawl = Input { buttons: i.buttons & (btn::FWD | btn::BACK | btn::LEFT | btn::RIGHT) | btn::PRONE, slot: 255, ..*i };
        let i = if self.down { &crawl } else { i };
        self.yaw = if i.yaw.is_finite() { i.yaw } else { 0.0 };
        let old = self.pitch + self.give;
        self.pitch = if i.pitch.is_finite() { i.pitch.clamp(-1.54, 1.54) } else { 0.0 };
        // hinila pababa habang sumisipa ang baril: sipa muna ang nababawasan, para hindi lumubog ang tutok pagkatapos
        self.give = (old - self.pitch).clamp(0.0, self.punch[0].max(0.0));
        if self.give > 0.0 {
            self.punch[0] -= self.give;
            ev.push(SimEvent::Give(self.give));
        }
        let jump = i.has(btn::JUMP) && !self.jump_held;
        self.jump_held = i.has(btn::JUMP);
        match self.mode {
            Mode::Plane => {
                self.pos += self.vel * DT;
                let edge = MAP * 0.47;
                if jump || self.pos.x.abs() > edge && self.pos.x * self.vel.x > 0.0 || self.pos.z.abs() > edge && self.pos.z * self.vel.z > 0.0 {
                    self.mode = Mode::Fall;
                    ev.push(SimEvent::Exit);
                }
            }
            Mode::Fall | Mode::Chute => self.air(i, w, jump, ev),
            Mode::Ride => self.riding(i, w, ev),
            Mode::Walk if self.vault.is_some() => self.vaulting(i),
            Mode::Walk => {
                self.movement(i, w, jump, ev);
                if self.vault.is_none() && !self.down {
                    self.weapons(i, w, ev);
                }
            }
        }
    }

    fn riding(&mut self, i: &Input, w: &World, ev: &mut Vec<SimEvent>) {
        // nakatayo ang nakasabit
        self.crouch = if self.seat.is_some_and(|s| s.seat >= HANG) { 0.0 } else { 1.0 };
        (self.prone, self.sprint, self.vault, self.grounded) = (0.0, 0.0, None, true);
        let seat = self.seat.map_or(0, |s| s.seat);
        let Some(mut c) = self.car else {
            if self.mount.is_some() {
                self.crouch = 0.0;
                return self.gunning(i, ev);
            }
            // pasahero: puwedeng bumaril; ang server ang naglalagay ng `pos`
            return self.weapons(i, w, ev);
        };
        let ax = |a, b| i.has(a) as i32 as f32 - i.has(b) as i32 as f32;
        let was = c;
        let hit = c.step(ax(btn::FWD, btn::BACK), ax(btn::LEFT, btn::RIGHT), i.has(btn::JUMP), w);
        ev.extend(c.nasira(&was).map(SimEvent::Sira));
        if hit > 3.0 {
            ev.push(SimEvent::Crash(hit));
        }
        if c.kind == Ride::Tank {
            // nakapirme sa mundo ang tutok: hindi ito nadadala ng liko o hilig ng katawan
            let t = std::f32::consts::TAU;
            let g;
            (c.turret, g) = c.tutok(was.muzzle().1);
            c.gun = g.clamp(TAAS.0, TAAS.1);
            // turret: sinusundan ang tingin, may bigat. Ang nais ay sa mundo, kaya isinasalin sa hilig ng katawan
            let (yaw, up) = c.tutok(look_dir(self.yaw, self.pitch));
            let d = yaw - c.turret;
            let d = d - (d / t).round() * t;
            c.tv = bigat(c.tv, d, TURRET_V, TURRET_A);
            c.turret += c.tv * DT;
            c.turret -= (c.turret / t).round() * t;
            c.gv = bigat(c.gv, up.clamp(TAAS.0, TAAS.1) - c.gun, ANGAT.0, ANGAT.1);
            c.gun += c.gv * DT;
            if i.has(btn::FIRE) && !self.trigger && c.rev <= 0.0 {
                c.rev = WeaponId::Kanyon.stats().reload;
                let (origin, dir) = c.muzzle();
                // tulak pabalik ng putok
                c.speed -= 1.5 * c.turret.cos();
                self.shots = self.shots.wrapping_add(1);
                ev.push(SimEvent::Fire { weapon: WeaponId::Kanyon, origin, dir, pellet: 0 });
            }
        } else if c.kind == Ride::Hukay {
            // umiikot ang katawan sa tingin; taas ng tingin = taas ng braso
            let t = std::f32::consts::TAU;
            let d = self.yaw - c.yaw - c.turret;
            let d = d - (d / t).round() * t;
            c.turret += d.clamp(-0.95 * DT, 0.95 * DT);
            c.turret -= (c.turret / t).round() * t;
            if i.has(btn::FIRE) && !self.trigger && c.rev <= 0.0 {
                c.rev = HAMPAS;
            }
            let was = c.gun;
            let (want, rate) = if c.rev > HAMPAS - 0.55 { (-1.0, 3.8) } else { ((self.pitch * 1.8 + 0.12).clamp(-0.35, 1.0), 1.25) };
            c.gun += (want - c.gun).clamp(-rate * DT, rate * DT);
            if was > -0.9 && c.gun <= -0.9 {
                ev.push(SimEvent::Dig(c.scoop()));
            }
            if i.has(btn::AIM) && c.rev <= 0.0 {
                c.rev = 0.8;
                ev.push(SimEvent::Horn);
            }
        } else if c.kind == Ride::Dozer {
            if i.has(btn::FIRE) && !self.trigger {
                c.turret = if c.turret > 0.5 { 0.0 } else { 1.0 };
            }
            c.gun += (c.turret - c.gun).clamp(-1.1 * DT, 1.1 * DT);
            if i.has(btn::AIM) && c.rev <= 0.0 {
                c.rev = 0.8;
                ev.push(SimEvent::Horn);
            }
        } else if i.has(btn::FIRE) && !self.trigger {
            ev.push(SimEvent::Horn);
        }
        c.rev = (c.rev - DT).max(0.0);
        // kanang click; o apak sa silinyador habang nakapreno
        if c.kind == Ride::Jeep && c.rev <= 0.0 && (i.has(btn::AIM) || i.has(btn::JUMP) && i.has(btn::FWD) && c.speed.abs() < 0.5) {
            c.rev = 1.25;
            ev.push(SimEvent::Rev);
        }
        self.trigger = i.has(btn::FIRE);
        (self.aim, self.reload, self.cooldown) = (0.0, 0.0, 0.3);
        self.pos = c.seat(seat);
        self.vel = c.vel();
        self.car = Some(c);
    }

    /// Pagbagsak at parachute.
    fn air(&mut self, i: &Input, w: &World, jump: bool, ev: &mut Vec<SimEvent>) {
        let (sy, cy) = self.yaw.sin_cos();
        let f = Vec3::new(-sy, 0.0, -cy);
        let r = Vec3::new(cy, 0.0, -sy);
        let ax = |a, b| i.has(a) as i32 as f32 - i.has(b) as i32 as f32;
        let wish = (f * ax(btn::FWD, btn::BACK) + r * ax(btn::RIGHT, btn::LEFT)).normalize_or_zero();
        let ground = w.height(self.pos.x, self.pos.z).max(0.0);
        let high = self.pos.y - ground;
        let (target, rate) = if self.mode == Mode::Fall {
            // nakayuko paharap = mas mabilis bumagsak
            let dive = (-self.pitch / 1.2).clamp(0.0, 1.0) * i.has(btn::FWD) as i32 as f32;
            (wish * (24.0 - 6.0 * dive) - Vec3::Y * (42.0 + 20.0 * dive), 0.9)
        } else {
            (f * 5.0 + wish * 8.0 - Vec3::Y * if i.has(btn::CROUCH) { 11.0 } else { 6.2 }, 1.6)
        };
        let k = 1.0 - (-rate * DT).exp();
        self.vel += (target - self.vel) * k;
        if self.mode == Mode::Fall && (high < AUTO_CHUTE || (jump && high < 230.0)) {
            self.mode = Mode::Chute;
            self.vel.y = self.vel.y.max(-22.0);
            ev.push(SimEvent::Chute);
        }
        if self.mode == Mode::Chute {
            self.vel.y = self.vel.y.max(-22.0);
        }
        let (mut min, mut max) = self.bounds();
        let d = self.vel * DT;
        for (a, v) in [(0, d.x), (2, d.z)] {
            if move_axis(w, &mut min, &mut max, a, v) {
                self.vel[a] *= 0.3;
            }
        }
        let hit = move_axis(w, &mut min, &mut max, 1, d.y);
        self.pos = Vec3::new((min.x + max.x) * 0.5, min.y, (min.z + max.z) * 0.5);
        self.fence();
        let g = w.height(self.pos.x, self.pos.z).max(SWIM);
        if hit || self.pos.y <= g {
            self.pos.y = self.pos.y.max(g);
            self.mode = Mode::Walk;
            self.grounded = true;
            ev.push(if g <= SWIM { SimEvent::Splash } else { SimEvent::Land(5.0) });
            self.vel = Vec3::new(self.vel.x * 0.4, 0.0, self.vel.z * 0.4);
            self.cooldown = 0.5;
            self.trigger = true;
        }
    }
    fn fence(&mut self) {
        let e = MAP * 0.485;
        self.pos.x = self.pos.x.clamp(-e, e);
        self.pos.z = self.pos.z.clamp(-e, e);
    }
    pub fn swimming(&self) -> bool {
        self.mode == Mode::Walk && self.pos.y <= SWIM + 0.02
    }

    /// Hanapin kung may maaakyatan o malulusutan sa harap.
    fn ledge(&self, w: &World) -> Option<Vault> {
        let look = look_dir(self.yaw, 0.0);
        // diretso sa pader kahit pahilis ang tingin
        let flat = if look.x.abs() > look.z.abs() { Vec3::new(look.x.signum(), 0.0, 0.0) } else { Vec3::new(0.0, 0.0, look.z.signum()) };
        if let Some(v) = self.ledge_at(w, look, Vec3::ZERO).or_else(|| self.ledge_at(w, flat, Vec3::ZERO)) {
            return Some(v);
        }
        // hindi eksakto sa gitna ng bintana: umusog nang kaunti habang umaakyat
        let r = Vec3::new(-flat.z, 0.0, flat.x);
        let lean = if look.dot(r) < 0.0 { -1.0 } else { 1.0 };
        for k in [0.14f32, 0.28, 0.42, 0.56] {
            for m in [lean, -lean] {
                if let Some(v) = self.ledge_at(w, flat, r * k * m).filter(|v| v.over) {
                    return Some(v);
                }
            }
        }
        None
    }
    fn ledge_at(&self, w: &World, dir: Vec3, side: Vec3) -> Option<Vault> {
        let at = self.pos + side;
        // payat nang kaunti habang dumadaan, buong lapad sa babagsakan
        let room = |p: Vec3, h: f32, r: f32| !w.overlaps(p - Vec3::new(r, 0.0, r), p + Vec3::new(r, h, r)) && w.height(p.x, p.z) < p.y + 0.06;
        let free = |p: Vec3, h: f32| room(p + Vec3::Y * 0.02, h, RADIUS - 0.02);
        // gaano kalayo ang sagabal
        let far = if self.vel.with_y(0.0).length() > 2.0 { 12 } else { 9 };
        let near = (1..=far).map(|k| k as f32 * 0.09).find(|d| {
            let p = at + dir * *d;
            let r = Vec3::new(RADIUS, 0.0, RADIUS);
            w.overlaps(p - r + Vec3::Y * VAULT.0, p + r + Vec3::Y * 1.0)
        })?;
        let steps = ((VAULT.1 - VAULT.0) / 0.05) as i32;
        let edge = at + dir * (near + 0.2);
        let top = (0..=steps).map(|k| self.pos.y + VAULT.0 + k as f32 * 0.05).find(|y| free(edge.with_y(*y), TUCK_H))?;
        // sapat ba ang taas sa kinatatayuan para umangat
        if !free(self.pos.with_y(top), TUCK_H) || side != Vec3::ZERO && !(free(at.with_y(top), TUCK_H) && free((self.pos + side * 0.5).with_y(top), TUCK_H)) {
            return None;
        }
        // manipis na sagabal: lumampas sa kabila
        for d in [0.95, 1.15, 1.4] {
            let p = at + dir * (near + d);
            let y = w.floor(p, RADIUS, top + 0.1);
            if y > top - 0.42 {
                break;
            }
            let mid = |k: f32| free((at + dir * (near + d * k)).with_y(top), TUCK_H);
            let land = p.with_y((top - 1.3).max(y + 0.02));
            if mid(0.45) && mid(0.7) && mid(1.0) && room(land, CROUCH_H, RADIUS + 0.005) {
                return Some(Vault { from: self.pos, to: land, top, t: 0.0, over: true, side });
            }
        }
        // makapal: tumungtong sa ibabaw
        let p = (at + dir * (near + 0.42)).with_y(top);
        let y = w.floor(p, RADIUS, top + 0.02).min(top);
        let p = p.with_y(y + 0.01);
        (top - y < 0.12 && room(p, CROUCH_H, RADIUS + 0.005)).then_some(Vault { from: self.pos, to: p, top, t: 0.0, over: false, side })
    }
    fn vaulting(&mut self, i: &Input) {
        let Some(mut v) = self.vault else { return };
        v.t = (v.t + DT / v.secs()).min(1.0);
        self.pos = v.at(v.t);
        self.crouch = (self.crouch + DT / 0.14).min(1.0);
        self.prone = 0.0;
        self.aim = 0.0;
        self.sprint = 0.0;
        self.trigger = i.has(btn::FIRE);
        self.cooldown = self.cooldown.max(0.18);
        self.vault = Some(v);
        if v.t >= 1.0 {
            let on = (v.to - v.from).with_y(0.0).normalize_or_zero() * if v.over { 2.6 } else { 1.0 };
            self.vel = on;
            self.grounded = !v.over;
            self.vault = None;
        }
    }

    fn movement(&mut self, i: &Input, w: &World, jump: bool, ev: &mut Vec<SimEvent>) {
        let stats = self.weapon().stats();
        // Space sa harap ng railing, bintana o pader: akyat. Gumagana rin habang nasa ere at hawak ang Space.
        let hang = !self.grounded && i.has(btn::JUMP) && i.has(btn::FWD) && self.vel.y < 3.5 && self.vel.y > -7.0;
        if (jump || hang) && self.prone < 0.3 && !self.swimming()
            && let Some(v) = self.ledge(w)
        {
            self.vault = Some(v);
            self.heal = 0.0;
            self.reload = 0.0;
            self.wind = 0.0;
            self.vel = Vec3::ZERO;
            ev.push(SimEvent::Vault);
            return;
        }
        // dapa: tumayo lang kung may espasyo
        let low = i.has(btn::PRONE) && self.grounded && !self.swimming();
        let was_low = self.prone;
        self.prone = (self.prone + if low { DT / 0.5 } else { -DT / 0.45 }).clamp(0.0, 1.0);
        if self.prone < was_low {
            let (min, max) = self.bounds();
            if w.overlaps(min + Vec3::Y * 0.05, max) {
                self.prone = was_low;
            }
        }
        // yuko
        let dig = self.weapon() == WeaponId::Mortar && self.grounded && (i.has(btn::AIM) || self.aim > 0.3);
        let want = (i.has(btn::CROUCH) || low || dig || self.prone > 0.0) && !self.swimming();
        let old = self.crouch;
        self.crouch = (self.crouch + if want { DT / 0.16 } else { -DT / 0.16 }).clamp(0.0, 1.0);
        if self.crouch < old {
            let (min, max) = self.bounds();
            if w.overlaps(min + Vec3::Y * 0.05, max) {
                self.crouch = old;
            }
        }

        let (sy, cy) = self.yaw.sin_cos();
        let f = Vec3::new(-sy, 0.0, -cy);
        let r = Vec3::new(cy, 0.0, -sy);
        let ax = |a, b| i.has(a) as i32 as f32 - i.has(b) as i32 as f32;
        let wish = (f * ax(btn::FWD, btn::BACK) + r * ax(btn::RIGHT, btn::LEFT)).normalize_or_zero();
        let run = i.has(btn::SPRINT) && i.has(btn::FWD) && !i.has(btn::AIM) && !i.has(btn::FIRE) && self.crouch < 0.2 && self.heal == 0.0 && !self.swimming();
        self.sprint = (self.sprint + if run { DT / 0.25 } else { -DT / 0.15 }).clamp(0.0, 1.0);
        let wish = if dig { Vec3::ZERO } else { wish };
        let mut speed = RUN * stats.move_mult * (1.0 + (SPRINT - 1.0) * self.sprint);
        if i.has(btn::BACK) {
            speed *= 0.8;
        }
        speed *= 1.0 - 0.55 * self.crouch;
        speed *= 1.0 - 0.5 * self.prone;
        speed *= 1.0 - 0.42 * self.aim;
        if self.heal > 0.0 {
            speed *= 0.45;
        }
        if self.swimming() {
            speed *= 0.55;
        }
        if self.down {
            // usog lang: pareho ang bilis pa-abante at pa-atras
            speed = 0.52;
        }

        let target = wish * speed;
        let rate = match (self.grounded, wish == Vec3::ZERO) {
            (true, true) => 11.0,
            (true, false) => 10.0,
            (false, _) => 1.4,
        };
        let k = 1.0 - (-rate * DT).exp();
        self.vel.x += (target.x - self.vel.x) * k;
        self.vel.z += (target.z - self.vel.z) * k;

        if self.grounded && i.has(btn::JUMP) && self.crouch < 0.5 && !self.swimming() {
            self.vel.y = JUMP_V;
            self.grounded = false;
            self.heal = 0.0;
            ev.push(SimEvent::Jump);
        }
        self.vel.y -= GRAVITY * DT;

        let from = self.pos;
        let (mut min, mut max) = self.bounds();
        let start = (min, max);
        let d = self.vel * DT;
        let hx = move_axis(w, &mut min, &mut max, 0, d.x);
        let hz = move_axis(w, &mut min, &mut max, 2, d.z);
        if (hx || hz) && self.grounded {
            // subukang umakyat ng baitang
            let (mut m2, mut x2) = start;
            move_axis(w, &mut m2, &mut x2, 1, STEP_UP);
            let up = m2.y - start.0.y;
            move_axis(w, &mut m2, &mut x2, 0, d.x);
            move_axis(w, &mut m2, &mut x2, 2, d.z);
            let landed = move_axis(w, &mut m2, &mut x2, 1, -up);
            let dist = |m: Vec3| (m.x - start.0.x).powi(2) + (m.z - start.0.z).powi(2);
            if landed && dist(m2) > dist(min) + 1e-7 {
                (min, max) = (m2, x2);
            }
        }
        if min.x == start.0.x && hx {
            self.vel.x = 0.0;
        }
        if min.z == start.0.z && hz {
            self.vel.z = 0.0;
        }
        let was = self.grounded;
        // kapag pababa ng hagdan, dumikit sa tinatapakan
        let down = if was && self.vel.y <= 0.0 { d.y.min(-0.32) } else { d.y };
        let before = (min, max);
        let mut hy = move_axis(w, &mut min, &mut max, 1, down);
        if was && !hy && self.vel.y <= 0.0 {
            (min, max) = before;
            move_axis(w, &mut min, &mut max, 1, d.y);
        }
        self.pos = Vec3::new((min.x + max.x) * 0.5, min.y, (min.z + max.z) * 0.5);
        // lupa
        let mut g = w.height(self.pos.x, self.pos.z);
        let old_g = w.height(from.x, from.z);
        if self.pos.y < g + 0.05 && g > old_g + 1e-4 && w.normal(self.pos.x, self.pos.z).y < 0.62 && g > SWIM {
            // sobrang tarik: hindi maakyat
            self.pos.x = from.x;
            self.pos.z = from.z;
            let n = w.normal(from.x, from.z);
            self.vel.x = n.x * 1.5;
            self.vel.z = n.z * 1.5;
            g = old_g;
        }
        // paakyat na lupa sa ilalim ng mababang bubong: hindi na kasya
        if g > self.pos.y + 0.001 && g > SWIM {
            let (a, b) = self.bounds();
            let up = Vec3::Y * (g - self.pos.y);
            if w.overlaps(a + up + Vec3::Y * 0.05, b + up) && !w.overlaps(from - Vec3::new(RADIUS, -0.05, RADIUS), from + Vec3::new(RADIUS, self.height(), RADIUS)) {
                self.pos = from;
                (self.vel.x, self.vel.z) = (0.0, 0.0);
                g = old_g;
            }
        }
        let g = g.max(SWIM);
        if self.pos.y <= g || (was && !hy && self.vel.y <= 0.0 && self.pos.y - g < 0.4) {
            self.pos.y = g;
            hy = true;
        }
        self.fence();
        let fall = self.vel.y;
        self.grounded = hy && fall <= 0.0;
        if hy {
            self.vel.y = 0.0;
        }
        if self.grounded && !was {
            ev.push(if self.swimming() { SimEvent::Splash } else { SimEvent::Land(-fall) });
        }
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        (self.pos - Vec3::new(RADIUS, 0.0, RADIUS), self.pos + Vec3::new(RADIUS, self.height(), RADIUS))
    }

    /// Maitatayo ba rito ang mortar? Kailangang nakatigil, nasa lupa, at walang bubong o puno sa ibabaw.
    pub fn can_deploy(&self, w: &World) -> bool {
        let mouth = mortar_mouth(self.pos, self.yaw);
        self.mode == Mode::Walk && self.grounded && self.prone < 0.1 && !self.swimming() && self.vel.with_y(0.0).length() < 1.2
            && w.line_of_sight(self.eye(), mouth) && w.raycast(mouth, mortar_dir(self.yaw, 200.0), 70.0, true).is_none()
    }
    /// Nakatayo na at puwedeng magpaputok ang mortar.
    pub fn deployed(&self) -> bool {
        self.weapon() == WeaponId::Mortar && self.aim > 0.95
    }

    fn weapons(&mut self, i: &Input, w: &World, ev: &mut Vec<SimEvent>) {
        self.cooldown = (self.cooldown - DT).max(0.0);
        self.streak = (self.streak - DT * 9.0).max(0.0);
        self.bloom = (self.bloom - DT * 5.0).max(0.0);
        let gun = self.weapon().stats();
        let decay = (-if gun.auto { 7.5 } else { 5.0 } * DT).exp();
        // isa-isang putok: bumababa na ang dulo pagkalipas ng sandali; tuloy-tuloy: pagbitaw ng gatilyo
        let spraying = i.has(btn::FIRE) && self.mag.get(self.slot as usize).is_some_and(|m| *m > 0);
        if self.streak < 0.5 || if gun.auto { !spraying } else { self.cooldown < 60.0 / gun.rpm - 0.10 } {
            self.punch = self.punch.map(|p| p * decay);
        }

        // gamot
        if (10..12).contains(&i.slot) && self.heal == 0.0 && self.heals[i.slot as usize - 10] > 0 {
            self.heal_kind = i.slot - 10;
            self.heal = HEALS[self.heal_kind as usize].0;
            self.reload = 0.0;
            self.aim = 0.0;
            ev.push(SimEvent::HealStart(self.heal_kind));
        }
        if self.heal > 0.0 {
            self.aim = (self.aim - DT / 0.12).max(0.0);
            if i.has(btn::FIRE) && !self.trigger || (i.slot < 5 && i.slot != self.slot) {
                self.heal = 0.0;
            } else {
                self.heal = (self.heal - DT).max(0.0);
                if self.heal == 0.0 {
                    self.heals[self.heal_kind as usize] = self.heals[self.heal_kind as usize].saturating_sub(1);
                    ev.push(SimEvent::Healed(self.heal_kind));
                    self.cooldown = 0.3;
                }
                self.trigger = i.has(btn::FIRE);
                return;
            }
        }

        if i.slot < 5 && (i.slot != self.slot || i.slot == 4) && self.slots[i.slot as usize].is_some() {
            if i.slot == 4 && self.slot == 4 {
                // pindutin ulit: ang susunod na dala
                let t = self.throws();
                let at = t.iter().position(|x| Some(x.0) == self.slots[4]).unwrap_or(0);
                self.slots[4] = (1..=t.len()).map(|k| t[(at + k) % t.len()]).find(|x| x.1 > 0).map(|x| x.0);
            }
            self.slot = i.slot;
            self.draw();
            ev.push(SimEvent::Draw);
            return;
        }
        // pinindot na ang remote at wala nang C4: susunod na dala
        if self.slots[4] == Some(WeaponId::Remote) && self.c4_on == 0 && self.cooldown == 0.0 {
            self.sort_throw();
        }
        let id = self.weapon();
        let st = id.stats();
        let s = self.slot as usize;
        let pindot = i.has(btn::AIM) && !self.kanan;
        self.kanan = i.has(btn::AIM);
        if matches!(id, WeaponId::C4 | WeaponId::Remote) {
            let pisil = pindot || id == WeaponId::Remote && i.has(btn::FIRE) && !self.trigger;
            if pisil && self.c4_on > 0 && self.wind == 0.0 && self.cooldown == 0.0 {
                self.c4_on = 0;
                self.cooldown = 0.45;
                self.shots = self.shots.wrapping_add(1);
                ev.push(SimEvent::Pasabog);
            }
            if id == WeaponId::Remote {
                self.trigger = i.has(btn::FIRE);
                self.aim = 0.0;
                return;
            }
        }

        let mortar = id == WeaponId::Mortar;
        // sniper: nakasilip pa saglit pagkaputok para makita kung saan tumama, saka ikakasa
        let bolting = st.scope && st.bolt && self.cooldown > 0.1 && self.cooldown <= st.draw;
        let aiming = i.has(btn::AIM) && (self.reload == 0.0 || mortar) && st.aim_fov < 1.0 && !bolting && self.sprint < 0.5 && !self.swimming() && (!mortar || self.can_deploy(w));
        let rate = if mortar { (0.60, 0.30) } else if id == WeaponId::Rpg { (0.26, 0.16) } else { (0.18, 0.12) };
        self.aim = (self.aim + if aiming { DT / rate.0 } else { -DT / rate.1 }).clamp(0.0, 1.0);

        if self.reload > 0.0 {
            self.reload = (self.reload - DT).max(0.0);
            if self.reload == 0.0
                && let Some(a) = st.ammo
            {
                let take = (st.mag - self.mag[s]).min(self.pool[a as usize]);
                self.mag[s] += take;
                self.pool[a as usize] -= take;
            }
            self.trigger = i.has(btn::FIRE);
            return;
        }
        let pressed = i.has(btn::FIRE);
        if let Some(a) = st.ammo {
            let can = self.mag[s] < st.mag && self.pool[a as usize] > 0 && self.cooldown == 0.0;
            if can && (i.has(btn::RELOAD) || self.mag[s] == 0 && (pressed || st.mag == 1)) {
                self.reload = st.reload;
                self.trigger = pressed;
                ev.push(SimEvent::Reload);
                return;
            }
        }
        let mut fire = pressed && (st.auto || !self.trigger);
        self.trigger = pressed;
        if id == WeaponId::Trip {
            if fire && self.cooldown == 0.0 && self.sprint <= 0.6 && !self.swimming() && self.grounded {
                match kawad(w, self.eye(), look_dir(self.yaw, self.pitch)) {
                    Some((a, b, n)) => {
                        self.cooldown = 60.0 / st.rpm;
                        self.shots = self.shots.wrapping_add(1);
                        self.trips = self.trips.saturating_sub(1);
                        ev.push(SimEvent::Lagay { a, b, n });
                        self.sort_throw();
                    }
                    None => {
                        self.cooldown = 0.3;
                        ev.push(SimEvent::DryFire);
                    }
                }
            }
            return;
        }
        if id.throwable() {
            // bwelo muna; nananatiling nakataas ang kamay habang hawak ang click, at bibitaw pagkabitaw
            if self.wind == 0.0 {
                if fire && self.cooldown == 0.0 && self.sprint <= 0.6 && !self.swimming() {
                    self.wind = DT / WINDUP;
                    ev.push(SimEvent::Windup);
                }
                return;
            }
            self.wind = (self.wind + DT / WINDUP).min(1.0);
            if self.wind < 1.0 || pressed {
                return;
            }
            self.wind = 0.0;
            fire = true;
        }
        if !fire || self.cooldown > 0.0 || self.sprint > 0.6 || self.swimming() {
            return;
        }
        if st.ammo.is_some() && self.mag[s] == 0 {
            self.cooldown = 0.3;
            ev.push(SimEvent::DryFire);
            return;
        }
        if mortar && self.aim < 0.95 {
            return;
        }
        self.cooldown = 60.0 / st.rpm;
        self.shots = self.shots.wrapping_add(1);
        let origin = self.eye();
        if id.throwable() {
            let n = match id {
                WeaponId::Frag => &mut self.frags,
                WeaponId::Molotov => &mut self.molos,
                WeaponId::C4 => &mut self.c4s,
                _ => &mut self.smokes,
            };
            *n = n.saturating_sub(1);
            let (origin, vel) = self.hagis();
            self.c4_on += (id == WeaponId::C4) as u8;
            ev.push(SimEvent::Throw { weapon: id, origin, vel });
            self.sort_throw();
            return;
        }
        if st.ammo.is_some() {
            self.mag[s] -= 1;
        }
        if mortar {
            // kaunting layo sa tinutukan, mas malaki kapag malayo
            let n = self.shots.wrapping_mul(32);
            let far = mortar_range(self.pitch);
            let (a, k) = (self.yaw + (hash(n) - 0.5) * 0.022, far * (1.0 + (hash(n + 1) - 0.5) * 0.030));
            ev.push(SimEvent::Fire { weapon: id, origin: mortar_mouth(self.pos, self.yaw), dir: mortar_dir(a, k), pellet: 0 });
            return;
        }
        let spread = self.spread_deg().to_radians();
        let zero = if st.speed > 0.0 && !id.melee() { id.zeroed() } else { 0.0 };
        for p in 0..st.pellets {
            let n = self.shots.wrapping_mul(32).wrapping_add(p as u32 * 2);
            let a = hash(n) * std::f32::consts::TAU;
            let m = hash(n + 1).sqrt() * spread;
            let yaw = self.yaw + self.punch[1] + a.cos() * m;
            let pitch = self.pitch + self.give + self.punch[0] + zero + a.sin() * m;
            ev.push(SimEvent::Fire { weapon: id, origin, dir: look_dir(yaw, pitch), pellet: p });
        }

        self.bloom = (self.bloom + st.spread[2]).min(st.spread[3]);
        // malakas ang unang putok, paakyat ang mga kasunod, tapos lumilihis ayon sa ugali ng baril
        let n = self.streak;
        let luck = hash(self.shots.wrapping_mul(32) + 31) - 0.5;
        let side = st.pull * (n / 5.0).min(1.0) + (n * 0.55).sin() * (n / 4.0).min(1.2) * 0.7 + luck * 0.9;
        let up = if n < 0.5 { 1.3 } else if n < 9.0 { 1.0 } else { 0.5 };
        // may paa ang machine gun: halos hindi sumisipa kapag nakadapa
        let rest = if id == WeaponId::Mg5 { 0.62 } else { 0.32 };
        let ease = 1.0 - 0.20 * self.crouch * (1.0 - self.prone) - 0.12 * self.aim - rest * self.prone;
        self.punch[0] = (self.punch[0] + (st.recoil.0 * up * ease * (1.0 + luck * 0.25)).to_radians()).min(0.22);
        self.punch[1] = (self.punch[1] + (st.recoil.1 * side * ease).to_radians()).clamp(-0.16, 0.16);
        self.streak += 1.0 + self.cooldown * 9.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub pos: Vec3,
    pub yaw: f32,
    pub crouch: f32,
    pub prone: f32,
    /// Nakadown: nakasalampak, kaya mas mataas kaysa sa nakadapa.
    pub down: bool,
    /// Gaano kataas o kababa ang paa ng nakadapa kumpara sa ulo.
    pub tail: f32,
}
pub fn height(crouch: f32, prone: f32) -> f32 {
    let c = STAND_H + (CROUCH_H - STAND_H) * crouch;
    c + (PRONE_H - c) * prone
}
/// Haba ng katawan ng nakadapa mula sa ulo.
pub const LYING: f32 = 1.45;
/// Taas ng tinutuntungan sa paanan ng nakadapa, kumpara sa ulo.
pub fn lying_tail(w: &World, pos: Vec3, yaw: f32) -> f32 {
    let p = pos - look_dir(yaw, 0.0) * LYING;
    (w.floor(p, 0.05, pos.y + 0.9) - pos.y).clamp(-0.9, 0.9)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    Head,
    Body,
    Legs,
}

fn ray_capsule(o: Vec3, d: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    // pinakamalapit na punto ng ray sa segment, tapos sphere test doon
    let u = b - a;
    let w = o - a;
    let (uu, ud, uw, dw) = (u.dot(u), u.dot(d), u.dot(w), d.dot(w));
    let den = uu - ud * ud;
    let s = if den.abs() < 1e-6 { 0.0 } else { ((uw - ud * dw) / den).clamp(0.0, 1.0) };
    let c = a + u * s;
    let oc = o - c;
    let bq = oc.dot(d);
    let disc = bq * bq - (oc.length_squared() - r * r);
    if disc < 0.0 {
        return None;
    }
    let t = -bq - disc.sqrt();
    (t >= 0.0).then_some(t)
}

pub fn hit_player(o: Vec3, d: Vec3, p: &Pose) -> Option<(f32, Part)> {
    let h = height(p.crouch, 0.0);
    let y = |v: f32| p.pos + Vec3::Y * v;
    let fwd = look_dir(p.yaw, 0.0);
    let mut best: Option<(f32, Part)> = None;
    // nakadapa: pahiga ang mga kapsula, nakasunod sa libis
    let lie = |back: f32, up: f32| p.pos - fwd * back + Vec3::Y * (up + p.tail * back / LYING);
    let flat = [(ray_capsule(o, d, lie(-0.06, 0.33), lie(0.02, 0.33), 0.135), Part::Head), (ray_capsule(o, d, lie(0.2, 0.22), lie(0.62, 0.2), 0.21), Part::Body), (ray_capsule(o, d, lie(0.8, 0.14), lie(1.5, 0.1), 0.15), Part::Legs)];
    // nakadown: nakasalampak, nasa kaliwa ang mga binti at nakasandal sa kanan
    let side = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
    let sit = |x: f32, up: f32, f: f32| p.pos + side * x + fwd * f + Vec3::Y * up;
    let down = [(ray_capsule(o, d, sit(0.26, 0.70, 0.12), sit(0.27, 0.78, 0.13), 0.135), Part::Head), (ray_capsule(o, d, sit(0.0, 0.20, 0.0), sit(0.20, 0.50, 0.08), 0.20), Part::Body), (ray_capsule(o, d, sit(-0.06, 0.15, 0.0), sit(-0.50, 0.20, -0.06), 0.17), Part::Legs)];
    let tall = [
        (ray_capsule(o, d, y(h - 0.17) + fwd * 0.03, y(h - 0.1) + fwd * 0.03, 0.135), Part::Head),
        (ray_capsule(o, d, y(h * 0.53), y(h - 0.46), 0.25), Part::Body),
        (ray_capsule(o, d, y(0.15), y(h * 0.45), 0.2), Part::Legs),
    ];
    for (t, part) in if p.down { down } else if p.prone > 0.6 { flat } else { tall } {
        if let Some(t) = t
            && best.is_none_or(|b| t < b.0)
        {
            best = Some((t, part));
        }
    }
    best
}

/// Bilis ng bato (m/s).
pub const THROW_V: f32 = 17.0;
/// Bilis ng C4: iniaabot lang o inihahagis nang malapit.
pub const DIKIT_V: f32 = 9.0;
/// Pinakamahabang alambre ng trip bomb, at taas nito kapag nakatayo sa lupa.
pub const KAWAD: f32 = 6.0;
pub const KAWAD_Y: f32 = 0.30;
/// Saan ilalagay ang trip bomb kung dito nakatingin: ang bomba, ang dulo ng alambre, at ang tayo ng kinakabitan.
/// Sa pader: papunta sa katapat na pader, o sa tulos sa lupa. Sa lupa: dalawang tulos, pahalang sa tingin mo.
pub fn kawad(w: &World, eye: Vec3, dir: Vec3) -> Option<(Vec3, Vec3, Vec3)> {
    let h = w.raycast(eye, dir, 3.0, false)?;
    let p = eye + dir * h.t;
    // dulong walang masabitan: tulos sa lupa, kung patag-patag
    let tulos = |q: Vec3| {
        let g = w.floor(q, 0.04, q.y + 0.5);
        ((g - q.y + KAWAD_Y).abs() < 0.75 && g > 0.05).then_some(q.with_y(g + KAWAD_Y))
    };
    if h.normal.y < 0.6 {
        let n = h.normal.with_y(0.0).normalize_or_zero();
        if n == Vec3::ZERO {
            return None;
        }
        let a = p + n * 0.05;
        // masyadong mataas: walang tatama
        if a.y - w.floor(a, 0.04, a.y) > 1.7 {
            return None;
        }
        if let Some(k) = w.raycast(a, n, KAWAD, false).filter(|k| k.t > 0.7) {
            return Some((a, a + n * k.t, n));
        }
        let b = tulos((a + n * 3.2).with_y(w.floor(a + n * 3.2, 0.04, a.y + 0.3) + KAWAD_Y))?;
        return clear(w, a, b).then_some((a, b, n));
    }
    let side = Vec3::new(-dir.z, 0.0, dir.x).normalize_or(Vec3::X);
    let mid = p + Vec3::Y * KAWAD_Y;
    let end = |s: Vec3| match w.raycast(mid, s, 1.5, false) {
        Some(k) if k.t > 0.25 => Some(mid + s * (k.t - 0.02)),
        Some(_) => None,
        None => tulos(mid + s * 1.5),
    };
    let (a, b) = (end(-side)?, end(side)?);
    clear(w, a, b).then_some((a, b, Vec3::Y))
}
fn clear(w: &World, a: Vec3, b: Vec3) -> bool {
    let d = b - a;
    let l = d.length();
    l > 0.5 && w.raycast(a + d / l * 0.04, d / l, l - 0.08, false).is_none()
}
/// Daraanan ng ibinato hanggang sa unang dapo sa lupa: mga punto (30 bawat segundo), ang dadapuan, at ang tayo ng ibabaw nito.
/// Tumatalbog sa pader gaya ng totoong granada.
pub fn landas(w: &World, origin: Vec3, vel: Vec3) -> (Vec<Vec3>, Option<(Vec3, Vec3)>) {
    let mut f = Frag { pos: origin, vel, fuse: 9.0 };
    let mut path = vec![origin];
    for k in 0..240 {
        let was = f;
        f.step(w);
        let fell = was.vel - Vec3::Y * 14.0 * DT;
        if f.vel.distance_squared(fell) > 0.01 {
            let dir = fell.normalize_or(Vec3::NEG_Y);
            path.push(f.pos);
            if let Some(h) = w.raycast(was.pos, dir, fell.length() * DT + 0.10, false).filter(|h| h.normal.y > 0.5) {
                return (path, Some((f.pos - h.normal * 0.06, h.normal)));
            }
        } else if k % 2 == 1 {
            path.push(f.pos);
        }
        if f.pos.y < -2.0 {
            break;
        }
    }
    (path, None)
}
/// Gaya ng `landas`, pero dumidikit sa unang tatamaan (C4).
pub fn landas_dikit(w: &World, mut pos: Vec3, mut vel: Vec3) -> (Vec<Vec3>, Option<(Vec3, Vec3)>) {
    let mut path = vec![pos];
    for k in 0..240 {
        vel.y -= 14.0 * DT;
        let len = vel.length() * DT;
        let dir = vel.normalize_or(Vec3::NEG_Y);
        if let Some(h) = w.raycast(pos, dir, len + 0.05, false) {
            path.push(pos + dir * h.t);
            return (path, Some((pos + dir * h.t, h.normal)));
        }
        pos += dir * len;
        if k % 2 == 1 {
            path.push(pos);
        }
    }
    (path, None)
}
#[derive(Clone, Copy)]
pub struct Frag {
    pub pos: Vec3,
    pub vel: Vec3,
    pub fuse: f32,
}
impl Frag {
    pub fn step(&mut self, w: &World) -> Option<Surface> {
        self.fuse -= DT;
        self.vel.y -= 14.0 * DT;
        let len = self.vel.length() * DT;
        if len < 1e-5 {
            return None;
        }
        let dir = self.vel.normalize();
        if let Some(h) = w.raycast(self.pos, dir, len + 0.06, false) {
            self.pos += dir * (h.t - 0.06).max(0.0);
            let vn = self.vel.dot(h.normal);
            self.vel = (self.vel - h.normal * vn * 1.4) * if h.normal.y > 0.5 { 0.7 } else { 0.85 };
            if self.vel.length() < 0.6 {
                self.vel = Vec3::ZERO;
            }
            return (vn < -1.5).then_some(h.surface);
        }
        self.pos += dir * len;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(p: &mut PlayerSim, w: &World, b: u16, n: usize) -> Vec<SimEvent> {
        let mut e = vec![];
        for _ in 0..n {
            let i = Input { buttons: b, slot: 255, yaw: p.yaw, pitch: p.pitch, ..Default::default() };
            p.step(&i, w, &mut e);
        }
        e
    }
    #[test]
    fn a_jump_throws_farther_and_the_line_is_true() {
        let w = World::isla();
        let at = Vec3::new(-452.0, 0.0, 688.0);
        let at = at.with_y(w.height(at.x, at.z));
        let far = |jump: bool, run_: bool| {
            let mut p = PlayerSim::spawn(at, Vec3::ZERO, Mode::Walk);
            (p.yaw, p.pitch) = (1.35, 0.35);
            let mut e = vec![];
            for k in 0..40 {
                let b = if run_ { btn::FWD } else { 0 } | if jump && k > 24 { btn::JUMP } else { 0 };
                let i = Input { buttons: b, slot: 255, yaw: p.yaw, pitch: p.pitch, ..Default::default() };
                p.step(&i, &w, &mut e);
                if jump && k > 26 && !p.grounded {
                    break;
                }
            }
            let (o, v) = p.hagis();
            let (path, hit) = landas(&w, o, v);
            let (hit, n) = hit.expect("may babagsakan");
            assert!(n.y > 0.5 && path.len() > 8);
            // ang guhit ay kapareho ng totoong lipad
            let mut f = Frag { pos: o, vel: v, fuse: 9.0 };
            let mut near = f32::MAX;
            for _ in 0..240 {
                f.step(&w);
                near = near.min(f.pos.distance(hit));
            }
            assert!(near < 0.12, "{near}");
            hit.with_y(0.0).distance(p.pos.with_y(0.0))
        };
        let (stand, hop, both) = (far(false, false), far(true, false), far(true, true));
        assert!(hop > stand * 1.12 && both > hop * 1.08, "{stand} {hop} {both}");
    }
    #[test]
    fn drops_and_lands_everywhere() {
        let w = World::isla();
        for k in 0..60 {
            let a = k as f32 * 0.7;
            let from = Vec3::new(a.cos() * 900.0, PLANE_Y, a.sin() * 900.0);
            let mut p = PlayerSim::spawn(from, -from.with_y(0.0).normalize() * PLANE_V, Mode::Plane);
            run(&mut p, &w, 0, 60 * (3 + k % 22));
            let e = run(&mut p, &w, btn::JUMP, 1);
            assert!(e.iter().any(|e| matches!(e, SimEvent::Exit)));
            let mut n = 0;
            while p.mode != Mode::Walk {
                run(&mut p, &w, btn::FWD, 1);
                n += 1;
                assert!(n < 60 * 90, "hindi lumapag: {:?}", p.pos);
            }
            p.slots[0] = Some(WeaponId::Ar4);
            for j in 0..40 {
                p.yaw = j as f32 * 1.3 + a;
                run(&mut p, &w, btn::FWD | btn::SPRINT | if j % 3 == 0 { btn::JUMP } else { 0 }, 90);
                let g = w.height(p.pos.x, p.pos.z).max(SWIM);
                assert!(p.pos.y >= g - 0.02, "lumubog sa lupa {} vs {g}", p.pos);
                let (a, b) = p.bounds();
                assert!(p.vault.is_some() || !w.overlaps(a + Vec3::splat(0.004), b - Vec3::splat(0.004)), "nasa loob ng pader {}", p.pos);
            }
        }
    }
    /// Subukan ang lahat ng bintana at railing na malapit sa bawat gusali: may malusutan ba at hindi ba lumulubog sa pader?
    #[test]
    fn vaults_through_windows_and_rails() {
        let w = World::isla();
        let mut stat = std::collections::BTreeMap::<String, (u32, u32)>::new();
        let mut seen = std::collections::HashSet::new();
        for o in &w.objects {
            if !seen.insert(o.prefab.clone()) {
                continue;
            }
            let e = w.extents[&o.prefab];
            let (a, b) = turn_box(e.0, e.1, o.rot);
            let s = stat.entry(o.prefab.clone()).or_default();
            for side in 0..4 {
                let len = if side % 2 == 0 { b.x - a.x } else { b.z - a.z };
                for k in 0..(len / 0.35) as i32 {
                    let u = k as f32 * 0.35 + 0.2;
                    let (p, yaw) = match side {
                        0 => (Vec3::new(a.x + u, 0.0, b.z + 1.2), 0.0),
                        1 => (Vec3::new(b.x + 1.2, 0.0, a.z + u), std::f32::consts::FRAC_PI_2),
                        2 => (Vec3::new(a.x + u, 0.0, a.z - 1.2), std::f32::consts::PI),
                        _ => (Vec3::new(a.x - 1.2, 0.0, a.z + u), -std::f32::consts::FRAC_PI_2),
                    };
                    let p = p + o.pos.with_y(0.0);
                    let p = p.with_y(w.floor(p.with_y(0.0), RADIUS, o.pos.y + 0.6) + 0.02);
                    let mut s_ = PlayerSim::spawn(p, Vec3::ZERO, Mode::Walk);
                    s_.yaw = yaw;
                    if w.overlaps(p - Vec3::new(0.3, -0.05, 0.3), p + Vec3::new(0.3, 1.8, 0.3)) {
                        continue;
                    }
                    s.1 += 1;
                    let mut done = false;
                    for n in 0..150 {
                        let e = run(&mut s_, &w, btn::FWD | if n % 12 == 0 { btn::JUMP } else { 0 }, 1);
                        done |= e.iter().any(|e| matches!(e, SimEvent::Vault));
                        if s_.vault.is_none() {
                            let (a, b) = s_.bounds();
                            assert!(!w.overlaps(a + Vec3::splat(0.004), b - Vec3::new(0.004, 0.08, 0.004)), "nasa loob ng pader {} {}", o.prefab, s_.pos);
                        }
                    }
                    let far = (s_.pos - p).with_y(0.0).dot(look_dir(yaw, 0.0));
                    s.0 += (done || far > 1.7) as u32;
                }
            }
        }
        println!("{stat:?}");
        // walang makakalusot sa mga ito kung sira ang vault
        assert!(stat["bahay1"].0 > 4, "{stat:?}");
    }
    /// Pahilis at hindi eksaktong lapit sa bintana: isang pindot lang ng Space habang naglalakad.
    #[test]
    fn windows_forgive_bad_aim() {
        let w = World::isla();
        let o = w.objects.iter().find(|o| o.prefab == "bahay1").unwrap();
        let (a, b) = turn_box(w.extents["bahay1"].0, w.extents["bahay1"].1, o.rot);
        let mut clean = vec![];
        for (yaw, n, len, at) in [(0.0f32, 0, b.x - a.x, 0.0), (std::f32::consts::PI, 1, b.x - a.x, 0.0), (std::f32::consts::FRAC_PI_2, 2, b.z - a.z, 0.0), (-std::f32::consts::FRAC_PI_2, 3, b.z - a.z, 0.0)] {
            let _: f32 = at;
            for k in 0..(len / 0.1) as i32 {
                let u = k as f32 * 0.1;
                let p = o.pos.with_y(0.0) + match n { 0 => Vec3::new(a.x + u, 0.0, b.z + 1.5), 1 => Vec3::new(a.x + u, 0.0, a.z - 1.5), 2 => Vec3::new(b.x + 1.5, 0.0, a.z + u), _ => Vec3::new(a.x - 1.5, 0.0, a.z + u) };
                clean.push((p.with_y(w.floor(p, RADIUS, o.pos.y + 0.6) + 0.02), yaw));
            }
        }
        let mut score = [0; 5];
        let mut worst = 0.0f32;
        for (p, yaw) in clean {
            for (n, skew) in [0.0f32, 0.30, -0.30, 0.55, -0.55].into_iter().enumerate() {
                let mut s = PlayerSim::spawn(p, Vec3::ZERO, Mode::Walk);
                s.yaw = yaw + skew;
                let mut through = false;
                for t in 0..110 {
                    let wall = w.overlaps(s.pos + look_dir(yaw, 0.0) * 0.55 - Vec3::new(0.1, -0.5, 0.1), s.pos + look_dir(yaw, 0.0) * 0.55 + Vec3::new(0.1, 1.0, 0.1));
                    let was = s.pos;
                    run(&mut s, &w, btn::FWD | if wall && t % 2 == 0 { btn::JUMP } else { 0 }, 1);
                    worst = worst.max((s.pos - was).with_y(0.0).length());
                    through |= s.vault.is_some_and(|v| v.over);
                }
                score[n] += (through && (s.pos - p).dot(look_dir(yaw, 0.0)) > 1.6) as i32;
            }
        }
        println!("lusot sa bintana ng bahay1 (diretso, 17 at 31 degrees na pahilis): {score:?}, pinakamabilis na galaw {worst:.2} m bawat tick");
        assert!(score.iter().all(|s| *s > 5) && worst < 0.25);
    }
    #[test]
    fn prone_lowers_and_stands_up() {
        let w = World::isla();
        let y = w.height(0.0, 0.0) + 0.5;
        let mut p = PlayerSim::spawn(Vec3::new(0.0, y, 0.0), Vec3::ZERO, Mode::Walk);
        run(&mut p, &w, btn::PRONE, 90);
        assert!(p.height() < 0.6 && p.grounded);
        let pose = Pose { pos: p.pos, yaw: p.yaw, crouch: p.crouch, prone: p.prone, down: p.down, tail: lying_tail(&w, p.pos, p.yaw) };
        // ang putok sa taas ng dibdib ng nakatayo ay lalampas sa nakadapa
        assert!(hit_player(p.pos + Vec3::new(0.0, 1.2, 5.0), -Vec3::Z, &pose).is_none());
        run(&mut p, &w, 0, 90);
        assert!(p.height() > 1.7);
    }
    #[test]
    fn inventory_and_reload() {
        let w = World::isla();
        let y = w.height(0.0, 0.0) + 40.0;
        let mut p = PlayerSim::spawn(Vec3::new(0.0, y, 0.0), Vec3::ZERO, Mode::Walk);
        assert!(p.take(Item::Gun(WeaponId::Ar4), 30).is_empty());
        p.take(Item::Ammo(Ammo::A556), 60);
        assert_eq!((p.slot, p.mag[0], p.pool[0]), (0, 30, 60));
        run(&mut p, &w, 0, 60);
        let e = run(&mut p, &w, btn::FIRE, 160);
        assert_eq!(e.iter().filter(|e| matches!(e, SimEvent::Fire { .. })).count(), 30);
        run(&mut p, &w, 0, 200);
        assert_eq!((p.mag[0], p.pool[0]), (30, 30));
        p.take(Item::Gun(WeaponId::Lr7), 5);
        let left = p.take(Item::Gun(WeaponId::Sm9), 30);
        assert_eq!(left, vec![(Item::Gun(WeaponId::Ar4), 30)]);
        p.take(Item::Vest(2), 150);
        assert_eq!(p.take(Item::Vest(1), 100), vec![(Item::Vest(1), 100)]);
        assert_eq!(p.vest, (2, 150));
    }
    #[test]
    fn recoil_climbs_and_can_be_held() {
        let w = World::isla();
        let y = w.height(0.0, 0.0) + 0.5;
        let shoot = |gun: WeaponId, hold: f32| {
            let mut p = PlayerSim::spawn(Vec3::new(0.0, y, 0.0), Vec3::ZERO, Mode::Walk);
            p.take(Item::Gun(gun), 30);
            run(&mut p, &w, 0, 90);
            let (mut wish, mut top) = (0.0f32, 0.0f32);
            for _ in 0..60 {
                // hinihila pababa ang mouse nang `hold` radians bawat tick
                wish -= hold;
                let mut e = vec![];
                p.step(&Input { buttons: btn::FIRE, slot: 255, pitch: wish, ..Default::default() }, &w, &mut e);
                wish += e.iter().map(|e| if let SimEvent::Give(x) = e { *x } else { 0.0 }).sum::<f32>();
                top = top.max(wish + p.punch[0]);
            }
            for _ in 0..90 {
                p.step(&Input { buttons: 0, slot: 255, pitch: wish, ..Default::default() }, &w, &mut vec![]);
            }
            (top.to_degrees(), (wish + p.punch[0]).to_degrees())
        };
        let (free, back) = shoot(WeaponId::Rk7, 0.0);
        let (held, after) = shoot(WeaponId::Rk7, 0.0018);
        println!("RK-7 isang segundo: walang kontra {free:.1} deg (bumalik sa {back:.2}), may kontra {held:.1} deg (naiwan sa {after:.2})");
        assert!(free > 5.0 && back.abs() < 0.2 && held < free * 0.7 && after > -1.2);
        assert!(shoot(WeaponId::Sm9, 0.0).0 < free);
    }
    #[test]
    fn mortar_needs_open_sky_and_standing_still() {
        let w = World::isla();
        let mut p = PlayerSim::spawn(Vec3::new(82.0, w.height(82.0, 218.0) + 0.1, 218.0), Vec3::ZERO, Mode::Walk);
        p.take(Item::Gun(WeaponId::Mortar), 1);
        p.take(Item::Ammo(Ammo::A81), 4);
        run(&mut p, &w, 0, 80);
        let at = p.pos;
        // kahit nakapindot ang W habang nakatayo ang mortar, hindi gumagalaw
        run(&mut p, &w, btn::AIM | btn::FWD, 90);
        assert!(p.deployed() && p.pos.distance(at) < 0.6 && p.crouch > 0.9, "{} {}", p.aim, p.pos.distance(at));
        let e = run(&mut p, &w, btn::AIM | btn::FIRE, 3);
        assert_eq!(e.iter().filter(|e| matches!(e, SimEvent::Fire { weapon: WeaponId::Mortar, .. })).count(), 1);
        // kusang naglalagay ng panibagong bala
        run(&mut p, &w, btn::AIM, 220);
        assert_eq!((p.mag[0], p.pool[Ammo::A81 as usize]), (1, 3));
        // sa loob ng simbahan: hindi maitatayo
        let o = w.objects.iter().find(|o| o.prefab == "simbahan").unwrap();
        p.pos = o.pos + Vec3::Y * 0.3;
        run(&mut p, &w, 0, 60);
        run(&mut p, &w, btn::AIM, 90);
        assert!(!p.deployed());
    }
    #[test]
    fn hitboxes() {
        let p = Pose { pos: Vec3::ZERO, yaw: 0.0, crouch: 0.0, prone: 0.0, down: false, tail: 0.0 };
        let hit = |y: f32, x: f32| hit_player(Vec3::new(x, y, 10.0), Vec3::NEG_Z, &p).map(|h| h.1);
        assert_eq!(hit(1.68, 0.0), Some(Part::Head));
        assert_eq!(hit(1.2, 0.0), Some(Part::Body));
        assert_eq!(hit(0.4, 0.0), Some(Part::Legs));
        assert_eq!(hit(1.2, 0.5), None);
        assert_eq!(hit(2.0, 0.0), None);
    }
}
