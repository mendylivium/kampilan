//! Mga supply crate: hulog ng eroplano na may parachute at pulang usok, at mga nakalapag na sa isla.
use crate::assets::Library;
use crate::fx::{Fx, Sfx};
use crate::isla::{Kits, spawn_parts};
use crate::session::{Session, Wish};
use crate::view::MainCam;
use bevy::prelude::*;
use shared::*;
use std::collections::HashMap;

pub struct Seen {
    e: Entity,
    open: bool,
    chute: Option<Entity>,
    landed: bool,
    /// Oras mula nang lumapag.
    t: f32,
    puff: f32,
}
pub fn model(k: &Krate) -> &'static str {
    match (k.air, k.open) { (false, false) => "krate0", (false, true) => "krate0_b", (true, false) => "krate1", _ => "krate1_b" }
}
pub fn sync(
    scenes: Res<crate::cars::CarScenes>, mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, kits: Res<Kits>, mut have: Local<HashMap<u8, Seen>>, mut q: Query<(&mut Transform, &mut Visibility), Without<crate::assets::ViewModelRoot>>, time: Res<Time>, mut fx: Fx, mut sfx: Sfx, cam: Query<&GlobalTransform, With<MainCam>>,
) {
    let dt = time.delta_secs();
    let crates = session.as_ref().map(|s| &s.crates);
    have.retain(|id, c| {
        let keep = crates.is_some_and(|m| m.get(id).is_some_and(|k| k.open == c.open));
        if !keep {
            commands.entity(c.e).try_despawn();
            // binuksan
            if let Some(k) = crates.and_then(|m| m.get(id)).filter(|k| k.open && !k.tank) {
                sfx.play("crate_bukas", 1.1, Some(k.pos + Vec3::Y * 0.6));
                for n in 0..6 {
                    let a = n as f32 * 1.05;
                    fx.puff(k.pos + Vec3::new(a.cos() * 0.6, 0.5, a.sin() * 0.5), Vec3::new(a.cos() * 0.8, 0.6, a.sin() * 0.8), 0.3, 1.2, 0.9, Color::srgba(0.66, 0.58, 0.45, 0.30));
                }
            }
        }
        keep
    });
    let Some(s) = session else { return };
    if !kits.ready() {
        return;
    }
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let now = s.now();
    // ang tankeng nakalapag ay nasa listahan na ng mga sasakyan
    for (id, k) in s.crates.iter().filter(|c| !(c.1.tank && c.1.open)) {
        let c = have.entry(*id).or_insert_with(|| {
            let e = commands.spawn((Transform::from_translation(k.pos).with_rotation(k.rot()), Visibility::Inherited)).id();
            if k.tank {
                let b = crate::cars::spawn_car(&mut commands, &scenes, 255, Ride::Tank, 1, Transform::default());
                commands.entity(b).insert((crate::cars::Hulog, ChildOf(e)));
            } else {
                spawn_parts(&mut commands, &lib, &kits, model(k), e, 0);
            }
            let landed = k.landed(now);
            let chute = (k.air && !landed).then(|| {
                let c = commands.spawn((if k.tank { Transform::from_xyz(0.0, 1.4, 0.0).with_scale(Vec3::splat(2.1)) } else { Transform::default() }, Visibility::Inherited, ChildOf(e))).id();
                spawn_parts(&mut commands, &lib, &kits, "krate_p", c, 0);
                c
            });
            Seen { e, open: k.open, chute, landed, t: 0.0, puff: 0.0 }
        });
        let high = k.height(now);
        let far = eye.distance(k.pos + Vec3::Y * high);
        if let Ok((mut t, mut v)) = q.get_mut(c.e) {
            v.set_if_neq(if far < if k.air { 1600.0 } else { 280.0 } { Visibility::Inherited } else { Visibility::Hidden });
            if !c.landed {
                // umuugoy sa ilalim ng parachute
                let n = time.elapsed_secs();
                let sway = (high / 12.0).min(1.0);
                t.translation = k.pos + Vec3::Y * high;
                t.rotation = Quat::from_euler(EulerRot::XYZ, (n * 0.9).sin() * 0.05 * sway, k.yaw + (n * 0.23).sin() * 0.4 * sway, (n * 0.7).cos() * 0.05 * sway);
            }
        }
        if !c.landed && k.landed(now) {
            c.landed = true;
            if let Ok((mut t, _)) = q.get_mut(c.e) {
                *t = Transform::from_translation(k.pos).with_rotation(k.rot());
            }
            sfx.far("crate_lapag", 1.2, k.pos, 22.0);
            for n in 0..14 {
                let a = n as f32 * 0.45;
                fx.puff(k.pos + Vec3::new(a.cos(), 0.15, a.sin()), Vec3::new(a.cos() * 2.4, 0.5, a.sin() * 2.4), 0.6, 1.9, 1.5, Color::srgba(0.66, 0.57, 0.43, 0.42));
            }
        }
        if !c.landed || !k.air {
            continue;
        }
        c.t += dt;
        // bumabagsak at nawawala ang tela
        if let Some(e) = c.chute {
            if c.t > 2.6 {
                commands.entity(e).try_despawn();
                c.chute = None;
            } else if let Ok((mut t, _)) = q.get_mut(e) {
                let f = (c.t / 2.2).min(1.0);
                *t = Transform { translation: Vec3::new(3.2 * f, 0.0, 0.0), rotation: Quat::from_rotation_z(-1.1 * f * f), scale: Vec3::new(1.0 - 0.25 * f, (1.0 - f).max(0.03), 1.0) };
            }
        }
        // pulang usok hangga't hindi nabubuksan
        if !k.open && !k.tank && far < 700.0 {
            c.puff -= dt;
            if c.puff <= 0.0 {
                c.puff = if far > 220.0 { 0.55 } else { 0.30 };
                let n = time.elapsed_secs() * 3.1;
                fx.puff(k.pos + Vec3::Y * 1.35, Vec3::new(0.7 + 0.3 * n.sin(), 2.3, 0.35 * n.cos()), 0.55, 1.3, 5.2, Color::srgba(0.74, 0.09, 0.06, 0.50));
            }
        }
    }
}
/// Crate na mabubuksan ng F.
pub fn beside(s: &Session, wish: &Wish) -> Option<(u8, bool)> {
    let me = s.me.filter(|m| m.mode == Mode::Walk && m.vault.is_none() && !m.down)?;
    let dir = look_dir(wish.yaw, 0.0);
    s.crates.iter().filter(|(_, c)| !c.open && c.landed(s.now())).map(|(id, c)| (*id, c, c.pos - me.pos)).filter(|(_, _, v)| v.length() < 2.6 && v.with_y(0.0).normalize_or(dir).dot(dir) > 0.3)
        .min_by(|a, b| a.2.length().total_cmp(&b.2.length())).map(|x| (x.0, x.1.air))
}

/// Usok ng crate at buntot ng rocket sa mga larawan.
#[derive(Component)]
pub struct Sample(pub u8);
/// Isang pagsabog para sa larawan.
#[derive(Resource)]
pub struct Putok(pub Vec3, pub f32, pub f32);
pub fn samples(q: Query<(&Sample, &Transform)>, mut fx: Fx, time: Res<Time>, mut n: Local<f32>, boom: Option<Res<Putok>>, mut commands: Commands, old: Query<Entity, Or<(With<crate::fx::Life>, With<crate::fx::Sabog>)>>) {
    if let Some(b) = boom.as_ref().filter(|b| b.2 < 0.0) {
        // hanay ng putok ng iba't ibang baril, bawat frame
        use shared::WeaponId::*;
        for (k, w) in [Ar4, Rk7, Sm9, Mg5, Vk12, Lr7, Ar4, Rk7, S38, Mg5, Vk12, Dm14].into_iter().enumerate() {
            fx.flash_world(w, b.0 + Vec3::new((k % 3) as f32 * 1.1, 2.3 - (k / 3) as f32 * 0.62, 0.0), Vec3::X);
        }
        commands.remove_resource::<Putok>();
        return;
    }
    if let Some(b) = boom {
        // isang pagsabog lang bawat larawan
        for e in &old {
            commands.entity(e).despawn();
        }
        fx.boom_old(b.0, b.1, b.0.y - 0.12, b.2);
        commands.remove_resource::<Putok>();
    }
    *n += time.delta_secs();
    for (s, t) in &q {
        if s.0 == 0 {
            let k = *n * 3.1;
            fx.puff(t.translation + Vec3::Y * 1.35, Vec3::new(0.7 + 0.3 * k.sin(), 2.3, 0.35 * k.cos()), 0.55, 1.3, 4.0, Color::srgba(0.74, 0.09, 0.06, 0.50));
            continue;
        }
        let d = t.rotation * Vec3::NEG_Z;
        fx.puff(t.translation - d * 0.55, -d * 5.0, 0.30, 1.6, 0.05, Color::LinearRgba(LinearRgba::new(16.0, 7.5, 2.2, 0.95)));
        for k in 0..12 {
            let w = (*n * 31.0 + k as f32 * 1.7).sin();
            fx.puff(t.translation - d * (0.9 + k as f32 * 0.9), Vec3::new(0.35 * w, 0.35 + 0.2 * w, 0.25), 0.34 + 0.07 * k as f32, 1.05, 0.9, Color::srgba(0.74, 0.73, 0.71, 0.12));
        }
    }
}
