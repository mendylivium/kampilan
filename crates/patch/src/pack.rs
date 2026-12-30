//! Paggawa ng release: bilugan ang mga modelo, siksikin ang bawat file, at isulat ang pak at ang listahan.
use crate::*;
use lzma_rust2::{XzOptions, XzWriter};
use std::io::Write;

fn xz(b: &[u8], exe: bool) -> Vec<u8> {
    let mut o = XzOptions::with_preset(if b.len() > 64 << 20 { 7 } else { 9 });
    if exe {
        o.prepend_pre_filter(lzma_rust2::FilterType::BcjX86, 0);
    }
    let mut w = XzWriter::new(Vec::new(), o).expect("xz");
    w.write_all(b).expect("xz");
    w.finish().expect("xz")
}
/// Pinakamaliit na paraan; sinisigurong bumabalik sa eksaktong laman.
pub fn squeeze(path: &str, b: &[u8]) -> (How, Vec<u8>) {
    if path.ends_with(".jpg") {
        let mut out = Cursor::new(vec![]);
        let f = lepton_jpeg::EnabledFeatures::compat_lepton_vector_write();
        if lepton_jpeg::encode_lepton(&mut Cursor::new(b), &mut out, &f, &lepton_jpeg::DEFAULT_THREAD_POOL).is_ok() {
            let o = out.into_inner();
            if o.len() < b.len() && unpack(How::Jpeg, &o, b.len() as u64).is_ok_and(|x| x == b) {
                return (How::Jpeg, o);
            }
        }
    }
    let exe = b.starts_with(b"MZ") || b.starts_with(b"\x7fELF");
    let o = xz(b, exe);
    if o.len() < b.len() {
        assert!(unpack(How::Xz, &o, b.len() as u64).is_ok_and(|x| x == b), "hindi bumalik: {path}");
        return (How::Xz, o);
    }
    (How::Raw, b.to_vec())
}

/// Bilugan ang mga numero ng isang .glb: 0.06 mm sa posisyon, 0.1 degree sa normal. Hindi kita, pero kalahati ang nababawas kapag siniksik.
pub fn round_glb(b: &mut [u8]) -> Option<()> {
    let u = |b: &[u8], at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize);
    if b.get(..4)? != b"glTF" {
        return None;
    }
    let n = u(b, 12)?;
    let j: serde_json::Value = serde_json::from_slice(b.get(20..20 + n)?).ok()?;
    let bin = 20 + n + 8;
    let mut step: HashMap<u64, f32> = HashMap::new();
    for m in j["meshes"].as_array()? {
        for p in m["primitives"].as_array()? {
            for (k, v) in p["attributes"].as_object()? {
                let g = match k.as_str() {
                    "POSITION" => 16384.0,
                    "NORMAL" | "TANGENT" => 512.0,
                    // negatibo: bigat ng mga buto, may sariling paraan sa ibaba
                    "WEIGHTS_0" if p["attributes"]["WEIGHTS_1"].is_null() => -1024.0,
                    k if k.starts_with("TEXCOORD") => 8192.0,
                    _ => continue,
                };
                step.insert(v.as_u64()?, g);
            }
        }
    }
    for (i, g) in step {
        let a = &j["accessors"][i as usize];
        let v = &j["bufferViews"][a["bufferView"].as_u64()? as usize];
        // float lang, at magkakadikit
        let w = match a["type"].as_str()? { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" => 4, _ => continue };
        if a["componentType"].as_u64()? != 5126 || v["byteStride"].as_u64().is_some_and(|s| s != w * 4) || !a["sparse"].is_null() {
            continue;
        }
        let at = bin + (v["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
        let len = (a["count"].as_u64()? * w * 4) as usize;
        if g < 0.0 {
            // dapat EKSAKTONG 1 ang kabuuan: ang kulang ay pinararami ng layo mula sa gitna ng mapa, at nababanat ang katawan
            for c in b.get_mut(at..at + len)?.chunks_exact_mut(16) {
                let mut v: [f32; 4] = std::array::from_fn(|k| f32::from_le_bytes(c[k * 4..k * 4 + 4].try_into().unwrap()));
                if (v.iter().sum::<f32>() - 1.0).abs() > 0.01 {
                    continue;
                }
                let top = (0..4).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap();
                v = v.map(|x| (x * -g).round() / -g);
                v[top] = 1.0 - (0..4).filter(|k| *k != top).map(|k| v[k]).sum::<f32>();
                for k in 0..4 {
                    c[k * 4..k * 4 + 4].copy_from_slice(&v[k].to_le_bytes());
                }
            }
            continue;
        }
        for c in b.get_mut(at..at + len)?.chunks_exact_mut(4) {
            let x = f32::from_le_bytes(c.try_into().unwrap());
            if x.is_finite() && x.abs() < 1000.0 {
                // walang negatibong zero
                c.copy_from_slice(&((x * g).round() / g + 0.0).to_le_bytes());
            }
        }
    }
    Some(())
}

/// Gawin ang `<out>.pak` at `<out>.json` mula sa folder ng release, at ilagay doon ang `files.json`.
pub fn pack(dir: &Path, out: &Path, version: &str, notes: Vec<String>) -> Result<(u64, u64), String> {
    let e = |e: std::io::Error| e.to_string();
    let mut list: Vec<(String, PathBuf)> = walk(dir).into_iter().map(|p| (p.strip_prefix(dir).unwrap().components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"), p)).filter(|x| x.0 != LIST && !x.0.starts_with(STAGE)).collect();
    list.sort();
    for (n, p) in list.iter().filter(|x| x.0.ends_with(".glb")) {
        let mut b = std::fs::read(p).map_err(e)?;
        round_glb(&mut b).ok_or(format!("hindi mabasa ang {n}"))?;
        std::fs::write(p, b).map_err(e)?;
    }
    let done: Vec<Mutex<Option<(u64, String, How, Vec<u8>, bool)>>> = list.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicU64::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed) as usize;
                let Some((n, p)) = list.get(i) else { return };
                let b = std::fs::read(p).expect(n);
                let exec = !n.contains('/') && (n.ends_with(".exe") || b.starts_with(b"\x7fELF"));
                let (how, z) = squeeze(n, &b);
                *done[i].lock().unwrap() = Some((b.len() as u64, hash(&b), how, z, exec));
            });
        }
    });
    let mut f = std::io::BufWriter::new(std::fs::File::create(out.with_extension("pak")).map_err(e)?);
    let (mut at, mut raw) = (0u64, 0u64);
    let mut seen: HashMap<String, (u64, u64, How)> = HashMap::new();
    let mut files = vec![];
    for ((path, _), d) in list.into_iter().zip(done) {
        let (size, hash, how, z, exec) = d.into_inner().unwrap().ok_or("kulang")?;
        raw += size;
        let (a, len, how) = match seen.get(&hash) {
            Some(x) => *x,
            None => {
                f.write_all(&z).map_err(e)?;
                let x = (at, z.len() as u64, how);
                at += x.1;
                seen.insert(hash.clone(), x);
                x
            }
        };
        files.push(File { path, size, hash, at: a, len, how, exec });
    }
    f.flush().map_err(e)?;
    let m = Manifest { version: version.trim_start_matches('v').into(), notes, files }.check()?;
    let text = serde_json::to_vec(&m).map_err(|e| e.to_string())?;
    std::fs::write(out.with_extension("json"), &text).map_err(e)?;
    std::fs::write(dir.join(LIST), &text).map_err(e)?;
    Ok((raw, at))
}
