use glam::Vec3;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
    pub shoot_through: bool,
    pub surface: Surface,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surface {
    Concrete,
    Metal,
    Wood,
    Dirt,
}

#[derive(Deserialize)]
struct RawBlock {
    min: [f32; 3],
    max: [f32; 3],
    mat: String,
    shoot_through: bool,
    decor: bool,
}

#[derive(Deserialize)]
struct RawProp {
    kind: String,
    pos: [f32; 3],
    rot: u8,
}

#[derive(Deserialize)]
struct RawMap {
    name: String,
    sizes: HashMap<String, [f32; 3]>,
    blocks: Vec<RawBlock>,
    props: Vec<RawProp>,
    spawns: [Vec<[f32; 3]>; 2],
    bounds: [f32; 4],
}

pub struct World {
    pub name: String,
    pub boxes: Vec<Aabb>,
    pub spawns: [Vec<Vec3>; 2],
    /// min x, max x, min z, max z
    pub bounds: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub t: f32,
    pub normal: Vec3,
    pub surface: Surface,
}

const BODEGA: &str = include_str!("../../../assets/maps/bodega.json");

impl World {
    pub fn bodega() -> World {
        Self::from_json(BODEGA).expect("bodega.json")
    }

    pub fn from_json(s: &str) -> Result<World, serde_json::Error> {
        let raw: RawMap = serde_json::from_str(s)?;
        let mut boxes: Vec<Aabb> = raw
            .blocks
            .iter()
            .filter(|b| !b.decor)
            .map(|b| Aabb {
                min: b.min.into(),
                max: b.max.into(),
                shoot_through: b.shoot_through,
                surface: match b.mat.as_str() {
                    "metal" | "corrugated" | "rail" => Surface::Metal,
                    "dirt" => Surface::Dirt,
                    _ => Surface::Concrete,
                },
            })
            .collect();
        for p in &raw.props {
            let s = raw.sizes[&p.kind];
            let (sx, sz) = if p.rot % 2 == 1 { (s[2], s[0]) } else { (s[0], s[2]) };
            let c = Vec3::from(p.pos);
            boxes.push(Aabb {
                min: c - Vec3::new(sx / 2.0, 0.0, sz / 2.0),
                max: c + Vec3::new(sx / 2.0, s[1], sz / 2.0),
                shoot_through: false,
                surface: match p.kind.as_str() {
                    "container" | "barrel" | "lamp" => Surface::Metal,
                    "crate" | "crate_big" | "pallets" => Surface::Wood,
                    "sandbags" => Surface::Dirt,
                    _ => Surface::Concrete,
                },
            });
        }
        Ok(World {
            name: raw.name,
            boxes,
            spawns: raw.spawns.map(|v| v.into_iter().map(Vec3::from).collect()),
            bounds: raw.bounds,
        })
    }

    pub fn overlaps(&self, min: Vec3, max: Vec3) -> bool {
        self.boxes.iter().any(|b| overlap(b, min, max))
    }

    pub fn raycast(&self, o: Vec3, d: Vec3, max_t: f32, bullets: bool) -> Option<RayHit> {
        let inv = d.recip();
        let mut best: Option<RayHit> = None;
        let mut limit = max_t;
        for b in &self.boxes {
            if bullets && b.shoot_through {
                continue;
            }
            let t0 = (b.min - o) * inv;
            let t1 = (b.max - o) * inv;
            let near = t0.min(t1);
            let far = t0.max(t1);
            let tn = near.max_element();
            let tf = far.min_element();
            if tn > tf || tn < 0.0 || tn >= limit {
                continue;
            }
            let normal = if tn == near.x {
                Vec3::new(-d.x.signum(), 0.0, 0.0)
            } else if tn == near.y {
                Vec3::new(0.0, -d.y.signum(), 0.0)
            } else {
                Vec3::new(0.0, 0.0, -d.z.signum())
            };
            limit = tn;
            best = Some(RayHit { t: tn, normal, surface: b.surface });
        }
        best
    }

    pub fn line_of_sight(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let len = d.length();
        len < 1e-3 || self.raycast(a, d / len, len - 0.01, true).is_none()
    }
}

fn overlap(b: &Aabb, min: Vec3, max: Vec3) -> bool {
    b.min.x < max.x && b.max.x > min.x && b.min.y < max.y && b.max.y > min.y && b.min.z < max.z && b.max.z > min.z
}

/// Igalaw ang kahon sa isang axis at ihinto sa unang sagabal. Ibinabalik kung may tinamaan.
pub fn move_axis(w: &World, min: &mut Vec3, max: &mut Vec3, axis: usize, delta: f32) -> bool {
    if delta == 0.0 {
        return false;
    }
    const SKIN: f32 = 0.001;
    let mut d = delta;
    let mut hit = false;
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    for bx in &w.boxes {
        if bx.min[a] >= max[a] || bx.max[a] <= min[a] || bx.min[b] >= max[b] || bx.max[b] <= min[b] {
            continue;
        }
        if delta > 0.0 {
            let gap = bx.min[axis] - max[axis];
            if gap >= -SKIN && gap - SKIN < d {
                d = (gap - SKIN).max(0.0);
                hit = true;
            }
        } else {
            let gap = bx.max[axis] - min[axis];
            if gap <= SKIN && gap + SKIN > d {
                d = (gap + SKIN).min(0.0);
                hit = true;
            }
        }
    }
    min[axis] += d;
    max[axis] += d;
    hit
}
