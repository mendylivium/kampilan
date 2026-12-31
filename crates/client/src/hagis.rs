//! Guhit ng babagsakan ng granada: tuldok-tuldok na linya mula sa kamay, bilog sa lupa, at lawak ng pinsala.
//! Iisang mesh lang na binabago bawat frame habang nakahawak sa bato.
use crate::isla::Isla;
use crate::session::{Session, Wish};
use crate::view::{Feel, MainCam};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::*;

#[derive(Component)]
pub struct Guhit;
/// Para sa larawan: ganitong bato ang iguhit kahit walang laban.
#[derive(Resource)]
pub struct Subok(pub WeaponId, pub Vec3, pub Vec3, pub Vec3);

#[derive(Default)]
struct Tela {
    p: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    i: Vec<u32>,
}
impl Tela {
    fn quad(&mut self, q: [Vec3; 4], c: [Vec4; 4]) {
        if self.p.len() >= DAMI * 4 {
            return;
        }
        let n = self.p.len() as u32;
        self.p.extend(q.map(|v| v.to_array()));
        self.c.extend(c.map(|v| v.to_array()));
        self.i.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
}
fn malambot(x: f32) -> f32 {
    crate::rig::smooth(x)
}
/// Pinakamaraming parihaba. Iisa ang laki ng mesh sa lahat ng frame: hindi na kailangang ilipat ng puwesto sa GPU.
const DAMI: usize = 420;
impl Tela {
    fn mesh(mut self) -> Mesh {
        self.p.resize(DAMI * 4, [0.0; 3]);
        self.c.resize(DAMI * 4, [0.0; 4]);
        self.i.resize(DAMI * 6, 0);
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; DAMI * 4])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; DAMI * 4])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
            .with_inserted_indices(Indices::U32(self.i))
    }
}

pub fn iguhit(
    mut commands: Commands, session: Option<Res<Session>>, wish: Res<Wish>, feel: Res<Feel>, isla: Res<Isla>, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>, subok: Option<Res<Subok>>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(&Mesh3d, &mut Visibility), With<Guhit>>, mut fade: Local<f32>,
) {
    if q.is_empty() {
        let mat = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Blend, cull_mode: None, depth_bias: 60.0, ..default() });
        commands.spawn((Guhit, Mesh3d(meshes.add(Tela::default().mesh())), MeshMaterial3d(mat), NoFrustumCulling, NotShadowCaster, NotShadowReceiver, Transform::default(), Visibility::Hidden));
        return;
    }
    let Ok((mesh, mut vis)) = q.single_mut() else { return };
    let live = session.as_ref().and_then(|s| s.me).filter(|m| m.weapon().throwable() && m.wind > 0.0 && matches!(m.mode, Mode::Walk) && !m.down).map(|mut m| {
        // ang tingin sa frame na ito, hindi sa huling tick
        (m.yaw, m.pitch) = (wish.yaw + wish.shift.x, wish.pitch + wish.shift.y);
        let (o, v) = m.hagis();
        (m.weapon(), o, v, feel.muzzle_world, m.wind)
    });
    let live = subok.map(|s| (s.0, s.1, s.2, s.3, 1.0)).or(live);
    let (Some((w, from, vel, hand, wind)), Ok(eye)) = (live, cam.single()) else {
        *fade = 0.0;
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    *fade = (*fade + time.delta_secs() * 6.0).min(1.0) * smooth_start(wind);
    let eye = eye.translation();
    let (path, hit) = if w == WeaponId::C4 { landas_dikit(&isla.0, from, vel) } else { landas(&isla.0, from, vel) };
    let (tint, wide) = match w {
        WeaponId::Smoke => (Vec3::new(0.10, 0.62, 1.0), 4.0),
        WeaponId::Molotov => (Vec3::new(1.0, 0.16, 0.01), 2.6),
        WeaponId::C4 => (Vec3::new(1.0, 0.40, 0.01), 7.4),
        _ => (Vec3::new(1.0, 0.40, 0.01), 6.0),
    };
    let mut t = Tela::default();
    // nagsisimula sa kamay at sumasanib sa totoong daraanan
    let off = if hand.distance(from) < 3.0 { hand - from } else { Vec3::new(0.0, -0.15, 0.0) };
    let mut run = 0.0;
    let pts: Vec<(Vec3, f32)> = path.iter().enumerate().map(|(k, p)| {
        if k > 0 {
            run += p.distance(path[k - 1]);
        }
        (*p + off * (1.0 - malambot(run / 6.0)), run)
    }).collect();
    let total = run.max(0.1);
    // mga putol na gumagapang papunta sa babagsakan
    let (dash, gap) = (0.42, 0.26);
    let flow = time.elapsed_secs() * 1.6 % (dash + gap);
    let at = |d: f32| {
        let k = pts.partition_point(|p| p.1 < d).clamp(1, pts.len() - 1);
        let (a, b) = (pts[k - 1], pts[k]);
        a.0.lerp(b.0, ((d - a.1) / (b.1 - a.1).max(1e-4)).clamp(0.0, 1.0))
    };
    if pts.len() > 1 {
        let mut d = flow - dash;
        while d < total {
            let (a, b) = (d.max(0.0), (d + dash).min(total));
            d += dash + gap;
            if b - a < 0.03 {
                continue;
            }
            for h in 0..2 {
                let (x, y) = (a + (b - a) * h as f32 * 0.5, a + (b - a) * (h + 1) as f32 * 0.5);
                let (p, q) = (at(x), at(y));
                let side = |v: Vec3| (q - p).cross(eye - v).normalize_or(Vec3::Y) * (0.012 + 0.0026 * v.distance(eye)).min(0.10);
                let glow = |d: f32| (tint * 1.5).extend(0.95 * malambot(d / 1.1) * *fade);
                t.quad([p - side(p), p + side(p), q + side(q), q - side(q)], [glow(x), glow(x), glow(y), glow(y)]);
            }
        }
    }
    if let Some((c, n)) = hit {
        let far = c.distance(eye);
        let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 5.0).sin();
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        // singsing na sumusunod sa hugis ng lupa
        let mut ring = |r: f32, w: f32, a: f32, drape: bool, teeth: bool| {
            const N: usize = 56;
            let p = |k: usize, r: f32| {
                let (s, co) = (k as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
                let p = c + (u * co + v * s) * r;
                if drape { p.with_y(isla.0.floor(p, 0.05, c.y + 1.2).max(c.y - 2.5) + 0.09) } else { p + n * 0.10 }
            };
            for k in 0..N {
                let (col, soft) = ((tint * 1.4).extend(a * *fade), (tint * 1.4).extend(0.0));
                t.quad([p(k, r - w), p(k, r), p(k + 1, r), p(k + 1, r - w)], if teeth { [col; 4] } else { [if w > r * 0.9 { col } else { col * 0.9 }; 4] });
                if drape {
                    // malambot na ningas papasok sa gitna
                    t.quad([p(k, r * 0.72), p(k, r), p(k + 1, r), p(k + 1, r * 0.72)], [soft, col * Vec4::new(1.0, 1.0, 1.0, 0.34), col * Vec4::new(1.0, 1.0, 1.0, 0.34), soft]);
                }
            }
        };
        let k = (far / 14.0).clamp(1.0, 2.6);
        ring((0.42 + 0.06 * pulse) * k, 0.10 * k, 0.95, false, false);
        ring(0.13 * k, 0.13 * k, 0.95, false, false);
        if n.y > 0.5 {
            ring(wide, 0.10 * k, 0.60, true, true);
        }
    }
    if let Some(mut m) = meshes.get_mut(&mesh.0) {
        *m = t.mesh();
    }
    vis.set_if_neq(Visibility::Inherited);
}
fn smooth_start(wind: f32) -> f32 {
    malambot(wind / 0.7)
}
