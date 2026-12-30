//! Buong daan ng update laban sa totoong HTTP server na may Range: bagong install, patch, putol na koneksyon, at pagkabit.
#![cfg(feature = "pack")]
use patch::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

struct Server {
    url: String,
    sent: Arc<AtomicU64>,
}
/// Bawat ika-`cut` na hiling ay pinuputol sa kalahati (0 = hindi kailanman).
fn serve(dir: PathBuf, cut: u32) -> Server {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let sent = Arc::new(AtomicU64::new(0));
    let (s2, count) = (sent.clone(), Arc::new(AtomicU32::new(0)));
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let (dir, sent, count) = (dir.clone(), s2.clone(), count.clone());
            std::thread::spawn(move || {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut c = c;
                loop {
                    let mut first = String::new();
                    if r.read_line(&mut first).unwrap_or(0) == 0 { return }
                    let mut range = None;
                    loop {
                        let mut h = String::new();
                        if r.read_line(&mut h).unwrap_or(0) == 0 { return }
                        if h.trim().is_empty() { break }
                        if let Some(v) = h.to_lowercase().trim().strip_prefix("range: bytes=") {
                            let (a, b) = v.split_once('-').unwrap();
                            range = Some((a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()));
                        }
                    }
                    let path = first.split(' ').nth(1).unwrap().trim_start_matches('/').to_string();
                    let Ok(b) = std::fs::read(dir.join(&path)) else {
                        c.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n").ok();
                        continue;
                    };
                    let (head, part) = match range {
                        Some((a, z)) => (format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {a}-{z}/{}\r\n", b.len()), &b[a..=z]),
                        None => ("HTTP/1.1 200 OK\r\n".to_string(), &b[..]),
                    };
                    c.write_all(format!("{head}Content-Length: {}\r\n\r\n", part.len()).as_bytes()).ok();
                    if range.is_some() && cut > 0 && count.fetch_add(1, Ordering::Relaxed) % cut == 0 {
                        c.write_all(&part[..part.len() / 2]).ok();
                        c.shutdown(std::net::Shutdown::Both).ok();
                        return;
                    }
                    if range.is_some() { sent.fetch_add(part.len() as u64, Ordering::Relaxed); }
                    c.write_all(part).ok();
                }
            });
        }
    });
    Server { url, sent }
}
fn tmp(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kmp-patch-{n}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn put(d: &Path, p: &str, b: &[u8]) {
    let q = d.join(p);
    std::fs::create_dir_all(q.parent().unwrap()).unwrap();
    std::fs::write(q, b).unwrap();
}
/// Laman na hindi basta nasisiksik.
fn noise(seed: u64, n: usize) -> Vec<u8> {
    let mut x = seed | 1;
    (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect()
}
fn update(dir: &Path, src: &Source) -> Result<(Plan, bool), String> {
    let m = latest(src)?.ok_or("wala")?;
    let p = Progress::default();
    let plan = plan(dir, &m, &p)?;
    fetch(dir, &m, &plan, src, &p)?;
    assert_eq!(p.done.load(Ordering::Relaxed), plan.bytes, "tama ang bilang ng progress bar");
    Ok((plan, apply(dir)?))
}
fn same(a: &Path, b: &Path) {
    let l = |d: &Path| { let mut v: Vec<_> = walk(d).into_iter().map(|p| (p.strip_prefix(d).unwrap().to_path_buf(), std::fs::read(&p).unwrap())).collect(); v.sort(); v };
    let (x, y) = (l(a), l(b));
    assert_eq!(x.iter().map(|f| &f.0).collect::<Vec<_>>(), y.iter().map(|f| &f.0).collect::<Vec<_>>());
    assert!(x == y, "magkaiba ang laman");
}
fn release(rel: &Path, web: &Path, v: &str) {
    pack::pack(rel, &web.join("Laro"), v, vec!["bago".into()]).unwrap();
}

#[test]
fn installs_then_downloads_only_what_changed() {
    let (rel, web, dir) = (tmp("rel"), tmp("web"), tmp("dir"));
    let exe = if cfg!(windows) { "kampilan.exe" } else { "kampilan" };
    put(&rel, exe, &[b"\x7fELF".as_slice(), &noise(1, 900_000)].concat());
    for k in 0..40 { put(&rel, &format!("assets/t/{k}.bin"), &noise(100 + k, 120_000)); }
    put(&rel, "assets/luma.txt", b"mawawala ito");
    put(&rel, "assets/kopya1.bin", &noise(100, 120_000));
    release(&rel, &web, "1.0.0");
    let s = serve(web.clone(), 3);
    let src = Source::at(&s.url, "Laro");
    let (p, on) = update(&dir, &src).unwrap();
    assert!(on && p.need.len() == 43);
    same(&rel, &dir);
    // sariling file ng player: hindi gagalawin
    put(&dir, "crash.txt", b"akin");
    // bagong bersyon: isa ang nagbago, isa ang nadagdag, isa ang nawala
    put(&rel, "assets/t/7.bin", &noise(999, 130_000));
    put(&rel, "assets/bago/x.bin", &noise(1000, 50_000));
    std::fs::remove_file(rel.join("assets/luma.txt")).unwrap();
    release(&rel, &web, "1.0.1");
    s.sent.store(0, Ordering::Relaxed);
    let (p, _) = update(&dir, &src).unwrap();
    assert_eq!((p.need.len(), &p.gone[..]), (2, &["assets/luma.txt".to_string()][..]));
    let sent = s.sent.load(Ordering::Relaxed);
    assert!(sent < 260_000, "{sent} bytes ang ipinadala para sa 180 KB na nagbago");
    assert_eq!(std::fs::read(dir.join("crash.txt")).unwrap(), b"akin");
    std::fs::remove_file(dir.join("crash.txt")).unwrap();
    same(&rel, &dir);
    assert_eq!(installed(&dir).unwrap().version, "1.0.1");
    // wala nang babaguhin; nasirang file: iyon lang ang aayusin
    assert!(update(&dir, &src).unwrap().0.need.is_empty());
    put(&dir, "assets/t/3.bin", b"sira");
    assert_eq!(update(&dir, &src).unwrap().0.need.len(), 1);
    same(&rel, &dir);
}

#[test]
fn an_interrupted_swap_is_finished_on_the_next_start() {
    let (rel, web, dir) = (tmp("rel2"), tmp("web2"), tmp("dir2"));
    for k in 0..6 { put(&rel, &format!("assets/{k}.bin"), &noise(k, 9_000)); }
    release(&rel, &web, "1.0.0");
    let s = serve(web.clone(), 0);
    let src = Source::at(&s.url, "Laro");
    update(&dir, &src).unwrap();
    for k in 0..6 { put(&rel, &format!("assets/{k}.bin"), &noise(50 + k, 9_000)); }
    release(&rel, &web, "1.1.0");
    let m = latest(&src).unwrap().unwrap();
    let p = Progress::default();
    let plan = plan(&dir, &m, &p).unwrap();
    fetch(&dir, &m, &plan, &src, &p).unwrap();
    // namatay ang kuryente pagkatapos ng dalawang file
    for k in 0..2 { std::fs::rename(dir.join(format!("update/new/assets/{k}.bin")), dir.join(format!("assets/{k}.bin"))).unwrap(); }
    std::fs::remove_file(dir.join("assets/2.bin")).unwrap();
    assert!(apply(&dir).unwrap());
    same(&rel, &dir);
    assert!(!apply(&dir).unwrap() && !dir.join("update").exists());
}

#[test]
fn bad_lists_and_bad_data_are_refused() {
    let list = |p: &str| format!(r#"{{"version":"1.0.0","files":[{{"p":"{p}","s":1,"h":"{}","a":0,"l":1,"k":"0"}}]}}"#, "0".repeat(64));
    assert!(Manifest::read(list("assets/a.jpg").as_bytes()).is_ok());
    for p in ["../a", "/etc/a", "assets/../../a", "C:/a", "a\\\\b", "", "update/new/a"] { assert!(Manifest::read(list(p).as_bytes()).is_err(), "{p}"); }
    assert!(newer("0.3.10", "0.3.9") && !newer("0.3.5", "0.3.5") && !newer("0.3.4", "0.3.5") && !newer("sira", "0.1.0"));
    // ibang laman sa pak: hindi ikakabit
    let (rel, web, dir) = (tmp("rel3"), tmp("web3"), tmp("dir3"));
    put(&rel, "a.bin", &noise(5, 5_000));
    release(&rel, &web, "1.0.0");
    let mut b = std::fs::read(web.join("Laro.pak")).unwrap();
    b[77] ^= 1;
    std::fs::write(web.join("Laro.pak"), b).unwrap();
    let s = serve(web, 0);
    assert!(update(&dir, &Source::at(&s.url, "Laro")).is_err() && !dir.join("a.bin").exists() && !dir.join("update/ready").exists());
}

#[test]
fn rounding_keeps_bone_weights_exact() {
    let mut b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/models/lakan.glb")).unwrap();
    let old = b.clone();
    pack::round_glb(&mut b).unwrap();
    assert!(b != old && b.len() == old.len());
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let j: serde_json::Value = serde_json::from_slice(&b[20..20 + n]).unwrap();
    let mut seen = 0;
    for p in j["meshes"].as_array().unwrap().iter().flat_map(|m| m["primitives"].as_array().unwrap()) {
        let Some(a) = p["attributes"]["WEIGHTS_0"].as_u64() else { continue };
        let a = &j["accessors"][a as usize];
        let at = 28 + n + (j["bufferViews"][a["bufferView"].as_u64().unwrap() as usize]["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
        for c in b[at..at + a["count"].as_u64().unwrap() as usize * 16].chunks_exact(16) {
            let v: Vec<f32> = c.chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect();
            assert!((v.iter().sum::<f32>() - 1.0).abs() < 1e-6 && v.iter().all(|x| *x >= 0.0), "{v:?}");
            seen += 1;
        }
    }
    assert!(seen > 1000);
}
