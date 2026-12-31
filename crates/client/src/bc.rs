//! Mipmaps at GPU texture compression (BC7 mode 6 at BC5), ginagawa habang naglo-load.
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Color,
    Normal,
    Data,
    /// Buhok: kulay na may manipis na hibla sa alpha; pinapanatili ang kapal nito sa bawat mip.
    Hibla,
}
/// Pinakamababang alpha na iginuguhit sa buhok (0.38).
const HIWA: f32 = 97.0;
fn kapal(l: &[u8], k: f32) -> f32 {
    l.iter().skip(3).step_by(4).filter(|a| **a as f32 * k > HIWA).count() as f32 / (l.len() / 4) as f32
}
fn itugma(l: &mut [u8], dapat: f32) {
    let (mut lo, mut hi) = (0.5, 6.0);
    for _ in 0..12 {
        let m = (lo + hi) * 0.5;
        if kapal(l, m) < dapat { lo = m } else { hi = m }
    }
    l.iter_mut().skip(3).step_by(4).for_each(|a| *a = (*a as f32 * hi).min(255.0) as u8);
}

fn shrink(src: &[u8], w: usize, h: usize, kind: Kind) -> Vec<u8> {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = Vec::with_capacity(nw * nh * 4);
    for y in 0..nh {
        for x in 0..nw {
            let i = (y * 2 * w + x * 2) * 4;
            let (dx, dy) = (if w > 1 { 4 } else { 0 }, if h > 1 { w * 4 } else { 0 });
            let q = [i, i + dx, i + dy, i + dx + dy];
            let px = |c: usize| q.map(|j| src[j + c] as f32);
            match kind {
                Kind::Normal => {
                    let n = [0, 1, 2].map(|c| px(c).iter().sum::<f32>() / 510.0 - 1.0);
                    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-4);
                    out.extend(n.map(|v| ((v / l * 0.5 + 0.5) * 255.0 + 0.5) as u8));
                    out.push(255);
                }
                Kind::Color => {
                    out.extend([0, 1, 2].map(|c| (px(c).iter().map(|v| v * v).sum::<f32>() / 4.0).sqrt() as u8));
                    // panatilihing makapal ang mga dahon sa malayo
                    out.push((px(3).iter().sum::<f32>() / 4.0 * 1.08).min(255.0) as u8);
                }
                Kind::Hibla => {
                    // ang kulay ay galing sa mismong hibla, hindi sa paligid nito
                    let (a, t) = (px(3), px(3).iter().sum::<f32>().max(1.0));
                    out.extend([0, 1, 2].map(|c| (px(c).iter().zip(&a).map(|(v, a)| v * v * a).sum::<f32>() / t).sqrt() as u8));
                    out.push((t / 4.0 + 0.5) as u8);
                }
                Kind::Data => out.extend([0, 1, 2, 3].map(|c| (px(c).iter().sum::<f32>() / 4.0 + 0.5) as u8)),
            }
        }
    }
    out
}

pub fn process(im: &mut Image, kind: Kind, bc: bool, half: bool) {
    let (mut w, mut h) = (im.width() as usize, im.height() as usize);
    let Some(mut level) = im.data.take() else { return };
    if level.len() != w * h * 4 || !w.is_power_of_two() || !h.is_power_of_two() {
        im.data = Some(level);
        return;
    }
    let dapat = if kind == Kind::Hibla { kapal(&level, 1.0) } else { 0.0 };
    if half && w > 1024 {
        level = shrink(&level, w, h, kind);
        (w, h) = (w / 2, h / 2);
        if kind == Kind::Hibla { itugma(&mut level, dapat) }
    }
    let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
    let mut data = Vec::with_capacity(level.len() * 4 / 3);
    let mut n = 0;
    loop {
        n += 1;
        if bc { encode(&level, w, h, kind, &mut data) } else { data.extend_from_slice(&level) }
        // tumigil sa 4x4: iyon ang pinakamaliit na BC block
        if w.min(h) <= 4 {
            break;
        }
        level = shrink(&level, w, h, kind);
        (w, h) = (w / 2, h / 2);
        if kind == Kind::Hibla { itugma(&mut level, dapat) }
    }
    im.texture_descriptor.size = size;
    im.texture_descriptor.mip_level_count = n;
    if bc {
        im.texture_descriptor.format = match kind {
            Kind::Color | Kind::Hibla => TextureFormat::Bc7RgbaUnormSrgb,
            Kind::Normal => TextureFormat::Bc5RgUnorm,
            Kind::Data => TextureFormat::Bc7RgbaUnorm,
        };
    }
    im.data = Some(data);
    im.asset_usage = RenderAssetUsages::RENDER_WORLD;
}

fn encode(src: &[u8], w: usize, h: usize, kind: Kind, out: &mut Vec<u8>) {
    let mut b = [[0u8; 4]; 16];
    for by in 0..h / 4 {
        for bx in 0..w / 4 {
            for y in 0..4 {
                for x in 0..4 {
                    let i = ((by * 4 + y) * w + bx * 4 + x) * 4;
                    b[y * 4 + x].copy_from_slice(&src[i..i + 4]);
                }
            }
            if kind == Kind::Normal {
                out.extend(bc4(b.map(|p| p[0])));
                out.extend(bc4(b.map(|p| p[1])));
            } else {
                out.extend(bc7(&b));
            }
        }
    }
}

fn bc4(v: [u8; 16]) -> [u8; 8] {
    let (lo, hi) = (*v.iter().min().unwrap(), *v.iter().max().unwrap());
    let mut bits = 0u64;
    if hi > lo {
        for (i, p) in v.iter().enumerate() {
            // 0 = hi, 1 = lo, 2..7 = hi -> lo
            let k = ((hi - p) as u32 * 14 + (hi - lo) as u32) / (2 * (hi - lo) as u32);
            let k = match k { 0 => 0, 7 => 1, k => k + 1 };
            bits |= (k as u64) << (3 * i);
        }
    }
    let mut o = [0; 8];
    (o[0], o[1]) = (hi, lo);
    o[2..].copy_from_slice(&bits.to_le_bytes()[..6]);
    o
}

fn bc7(b: &[[u8; 4]; 16]) -> [u8; 16] {
    let mut mean = [0f32; 4];
    for p in b {
        for c in 0..4 { mean[c] += p[c] as f32 / 16.0 }
    }
    // pangunahing direksyon ng kulay: ilang ulit ng power iteration
    let mut cov = [[0f32; 4]; 4];
    for p in b {
        let d: [f32; 4] = std::array::from_fn(|c| p[c] as f32 - mean[c]);
        for i in 0..4 { for j in 0..4 { cov[i][j] += d[i] * d[j] } }
    }
    let mut ax = [1.0f32, 1.1, 0.9, 0.5];
    for _ in 0..4 {
        let n: [f32; 4] = std::array::from_fn(|i| (0..4).map(|j| cov[i][j] * ax[j]).sum());
        let m = n.iter().fold(0f32, |a, v| a.max(v.abs()));
        if m < 1e-6 { break }
        ax = n.map(|v| v / m);
    }
    let len = ax.iter().map(|v| v * v).sum::<f32>().max(1e-6);
    let t: [f32; 16] = std::array::from_fn(|k| (0..4).map(|c| (b[k][c] as f32 - mean[c]) * ax[c]).sum::<f32>() / len);
    let (lo, hi) = t.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
    let q = |s: f32| -> [u8; 4] { std::array::from_fn(|c| ((mean[c] + ax[c] * s).clamp(0.0, 255.0) as u8) >> 1) };
    let (mut e0, mut e1) = (q(lo), q(hi));
    let span = (hi - lo).max(1e-6);
    let mut idx: [u8; 16] = std::array::from_fn(|k| ((t[k] - lo) / span * 15.0 + 0.5) as u8);
    if idx[0] > 7 {
        std::mem::swap(&mut e0, &mut e1);
        idx = idx.map(|i| 15 - i);
    }
    let mut v: u128 = 1 << 6;
    let mut at = 7;
    for c in 0..4 {
        v |= (e0[c] as u128) << at | (e1[c] as u128) << (at + 7);
        at += 14;
    }
    v |= 3 << at; // p-bits = 1 para eksaktong 255 ang buong alpha
    at += 2;
    for (k, i) in idx.iter().enumerate() {
        v |= (*i as u128) << at;
        at += if k == 0 { 3 } else { 4 };
    }
    v.to_le_bytes()
}

/// Lightmap ng mga gusali: 8-bit na sqrt(liwanag / 1.6) papuntang Rgb9e5, may bahagyang kulay ng langit at ng araw na tumatalbog.
pub fn sky_light(im: &Image) -> Image {
    let src = im.data.as_ref().expect("lightmap");
    let (w, h) = (im.width() as usize, im.height() as usize);
    let bpp = src.len() / (w * h);
    let mut out = vec![0u8; w * h * 4];
    for (o, p) in out.chunks_exact_mut(4).zip(src.chunks_exact(bpp)) {
        let v = if bpp == 2 { u16::from_le_bytes([p[0], p[1]]) as f32 / 65535.0 } else { p[0] as f32 / 255.0 };
        // iangat ang dilim: ang mata ay nasasanay sa loob ng bahay, ang screen ay hindi
        let v = v * v * 1.6;
        let v = if v < 1.0 { v.powf(0.66) } else { v } * 0.94 + 0.03;
        // sa dilim ay mas mainit ang talbog; sa labas ay kulay-langit
        let k = (v / 0.6).min(1.0);
        let c = [v * (1.12 - 0.20 * k), v, v * (0.86 + 0.26 * k)];
        let m = c[0].max(c[1]).max(c[2]).max(1e-6);
        let e = (m.log2().floor() as i32 + 1).clamp(-15, 16);
        let q = c.map(|v| ((v * 2f32.powi(9 - e) + 0.5) as u32).min(511));
        o.copy_from_slice(&(q[0] | q[1] << 9 | q[2] << 18 | ((e + 15) as u32) << 27).to_le_bytes());
    }
    let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
    let mut o = Image::new(size, TextureDimension::D2, out, TextureFormat::Rgb9e5Ufloat, RenderAssetUsages::RENDER_WORLD);
    o.sampler = ImageSampler::linear();
    o
}
