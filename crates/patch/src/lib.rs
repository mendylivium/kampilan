//! Update ng laro: listahan ng files (manifest) at isang malaking file (pak) na nasa GitHub Releases.
//! Bawat file sa pak ay hiwalay na naka-compress, kaya ang nagbago lang ang kinukuha (HTTP Range).
//! Ito rin ang gamit ng installer: ang bagong install ay update mula sa wala.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(feature = "pack")]
pub mod pack;

pub const REPO: &str = "mendylivium/kampilan";
#[cfg(windows)]
pub const NAME: &str = "Kampilan-Windows";
#[cfg(not(windows))]
pub const NAME: &str = "Kampilan-Linux";
/// Pangalan ng laro sa loob ng folder.
#[cfg(windows)]
pub const EXE: &str = "kampilan.exe";
#[cfg(not(windows))]
pub const EXE: &str = "kampilan";
/// Listahan ng naka-install; katabi ng laro.
pub const LIST: &str = "files.json";
const STAGE: &str = "update";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    #[serde(rename = "0")]
    Raw,
    #[serde(rename = "x")]
    Xz,
    /// JPEG na mas siniksik nang walang nawawala (Lepton).
    #[serde(rename = "j")]
    Jpeg,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Landas mula sa folder ng laro, `/` ang pagitan.
    #[serde(rename = "p")]
    pub path: String,
    #[serde(rename = "s")]
    pub size: u64,
    /// SHA-256 ng totoong laman.
    #[serde(rename = "h")]
    pub hash: String,
    /// Puwesto at haba sa pak.
    #[serde(rename = "a")]
    pub at: u64,
    #[serde(rename = "l")]
    pub len: u64,
    #[serde(rename = "k")]
    pub how: How,
    /// Program na pinapatakbo (chmod +x sa Linux).
    #[serde(rename = "x", default, skip_serializing_if = "std::ops::Not::not")]
    pub exec: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub version: String,
    /// Ano ang bago, isang linya bawat isa.
    #[serde(default)]
    pub notes: Vec<String>,
    pub files: Vec<File>,
}
impl Manifest {
    /// Bawal ang landas na lumalabas sa folder ng laro, at ang mga bilang na hindi makatotohanan.
    pub fn check(self) -> Result<Manifest, String> {
        let safe = |p: &str| !p.is_empty() && !p.contains(['\\', ':']) && Path::new(p).components().all(|c| matches!(c, Component::Normal(_))) && !p.starts_with(STAGE);
        let ok = self.files.iter().all(|f| safe(&f.path) && f.hash.len() == 64 && f.size < 1 << 31 && f.len < 1 << 31 && f.at.checked_add(f.len).is_some());
        if ok && parse(&self.version).is_some() { Ok(self) } else { Err("Sira ang listahan ng update.".into()) }
    }
    pub fn read(b: &[u8]) -> Result<Manifest, String> {
        serde_json::from_slice::<Manifest>(b).map_err(|_| "Hindi mabasa ang listahan ng update.".to_string())?.check()
    }
}

fn parse(v: &str) -> Option<[u32; 3]> {
    let mut i = v.trim_start_matches('v').split(['-', '+']).next()?.split('.').map(|x| x.parse().ok());
    Some([i.next()??, i.next()??, i.next()??])
}
/// Mas bago ba ang `a` kaysa sa `b`?
pub fn newer(a: &str, b: &str) -> bool {
    matches!((parse(a), parse(b)), (Some(a), Some(b)) if a > b)
}
pub fn hash(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}
fn hash_file(p: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut b = vec![0; 1 << 18];
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            return Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect());
        }
        h.update(&b[..n]);
    }
}
fn place(dir: &Path, path: &str) -> PathBuf {
    path.split('/').fold(dir.to_path_buf(), |d, p| d.join(p))
}
/// Ibalik sa dating laman.
pub fn unpack(how: How, b: &[u8], size: u64) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(size as usize);
    match how {
        How::Raw => out.extend_from_slice(b),
        How::Xz => {
            lzma_rust2::XzReader::new(Cursor::new(b), false).take(size + 1).read_to_end(&mut out).map_err(|e| e.to_string())?;
        }
        How::Jpeg => {
            lepton_jpeg::decode_lepton(&mut Cursor::new(b), &mut out, &lepton_jpeg::EnabledFeatures::compat_lepton_vector_read(), &lepton_jpeg::DEFAULT_THREAD_POOL).map_err(|e| e.to_string())?;
        }
    }
    Ok(out)
}

/// Saan kinukuha ang update.
#[derive(Clone, Debug)]
pub struct Source {
    base: String,
    /// Sariling server (pansubok): walang hiwalay na folder bawat bersyon.
    flat: bool,
    name: String,
}
impl Default for Source {
    fn default() -> Self {
        // KMP_UPDATE=http://127.0.0.1:8000 para sa pagsubok
        match std::env::var("KMP_UPDATE") {
            Ok(u) if !u.is_empty() => Source { base: u.trim_end_matches('/').into(), flat: true, name: NAME.into() },
            _ => Source { base: format!("https://github.com/{REPO}/releases"), flat: false, name: NAME.into() },
        }
    }
}
impl Source {
    pub fn at(base: &str, name: &str) -> Source {
        Source { base: base.trim_end_matches('/').into(), flat: true, name: name.into() }
    }
    fn list(&self) -> String {
        if self.flat { format!("{}/{}.json", self.base, self.name) } else { format!("{}/latest/download/{}.json", self.base, self.name) }
    }
    fn pak(&self, version: &str) -> String {
        if self.flat { format!("{}/{}.pak", self.base, self.name) } else { format!("{}/download/v{version}/{}.pak", self.base, self.name) }
    }
}
fn agent(limit: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(12))).timeout_recv_response(Some(Duration::from_secs(25))).timeout_global(limit).http_status_as_error(false).user_agent("Kampilan").build().into()
}
/// Pinakabagong listahan. `Ok(None)` kapag walang nakalagay na update.
pub fn latest(src: &Source) -> Result<Option<Manifest>, String> {
    let r = agent(Some(Duration::from_secs(40))).get(src.list()).call().map_err(|_| "Hindi maabot ang GitHub. May internet ba?".to_string())?;
    match r.status().as_u16() {
        200 => {
            let mut b = vec![];
            r.into_body().into_reader().take(8 << 20).read_to_end(&mut b).map_err(|_| "Naputol ang internet.".to_string())?;
            Manifest::read(&b).map(Some)
        }
        404 => Ok(None),
        s => Err(format!("Hindi makuha ang update (error {s}).")),
    }
}

/// Nangyayari ngayon; binabasa ng screen habang gumagana ang thread.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub all: AtomicU64,
    pub stop: AtomicBool,
}
impl Progress {
    pub fn part(&self) -> f32 {
        self.done.load(Ordering::Relaxed) as f32 / self.all.load(Ordering::Relaxed).max(1) as f32
    }
    fn start(&self, all: u64) {
        self.done.store(0, Ordering::Relaxed);
        self.all.store(all, Ordering::Relaxed);
    }
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}
/// Mga kailangang kunin, at mga file ng lumang bersyon na wala na sa bago.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub need: Vec<usize>,
    /// Laki ng ida-download.
    pub bytes: u64,
    /// Laki sa disk ng mga kukunin.
    pub size: u64,
    pub gone: Vec<String>,
}
/// Alin sa mga file ang iba o wala pa? Binabasa ang lahat, kaya sa hiwalay na thread dapat.
pub fn plan(dir: &Path, m: &Manifest, p: &Progress) -> Result<Plan, String> {
    p.start(m.files.iter().map(|f| f.size).sum());
    let staged = dir.join(STAGE).join("new");
    let next = AtomicU64::new(0);
    let need = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 4) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed) as usize;
                let Some(f) = m.files.get(i).filter(|_| !p.stopped()) else { return };
                let q = place(dir, &f.path);
                let same = std::fs::metadata(&q).is_ok_and(|x| x.is_file() && x.len() == f.size) && hash_file(&q).is_ok_and(|h| h == f.hash);
                if !same {
                    need.lock().unwrap().push(i);
                }
                p.done.fetch_add(f.size, Ordering::Relaxed);
            });
        }
    });
    if p.stopped() {
        return Err("Itinigil.".into());
    }
    let mut need = need.into_inner().unwrap();
    need.sort_unstable();
    // natapos nang i-download noong huling subok: hindi na bibilangin
    let fresh = |i: &&usize| { let f = &m.files[**i]; !std::fs::metadata(place(&staged, &f.path)).is_ok_and(|x| x.len() == f.size) };
    let mut seen = HashSet::new();
    let bytes = need.iter().filter(fresh).filter(|i| seen.insert(m.files[**i].at)).map(|i| m.files[*i].len).sum();
    let size = need.iter().map(|i| m.files[*i].size).sum();
    let keep: HashSet<&str> = m.files.iter().map(|f| f.path.as_str()).collect();
    let gone = installed(dir).map_or(vec![], |o| o.files.into_iter().map(|f| f.path).filter(|p| !keep.contains(p.as_str())).collect());
    Ok(Plan { need, bytes, size, gone })
}
/// Ang listahang kasama ng naka-install ngayon.
pub fn installed(dir: &Path) -> Option<Manifest> {
    Manifest::read(&std::fs::read(dir.join(LIST)).ok()?).ok()
}
/// Nakakasulat ba sa folder na ito?
pub fn writable(dir: &Path) -> bool {
    let t = dir.join(".kampilan-subok");
    let ok = std::fs::write(&t, b"x").is_ok();
    std::fs::remove_file(&t).ok();
    ok
}

/// I-download, buksan at i-check ang lahat ng kailangan papunta sa `update/new`. Kapag tapos na, may `update/ready`.
/// Ang mga natapos na ay hindi na uulitin kung maputol at subukan ulit.
pub fn fetch(dir: &Path, m: &Manifest, plan: &Plan, src: &Source, p: &Progress) -> Result<(), String> {
    let new = dir.join(STAGE).join("new");
    std::fs::create_dir_all(&new).map_err(|e| format!("Hindi makasulat sa folder ng laro: {e}"))?;
    p.start(plan.bytes);
    // magkaparehong laman, magkaparehong puwesto: isang download lang
    let mut by: HashMap<u64, Vec<usize>> = HashMap::new();
    for i in &plan.need {
        let f = &m.files[*i];
        let q = place(&new, &f.path);
        if std::fs::metadata(&q).is_ok_and(|x| x.len() == f.size) && hash_file(&q).is_ok_and(|h| h == f.hash) {
            continue;
        }
        std::fs::remove_file(&q).ok();
        by.entry(f.at).or_default().push(*i);
    }
    let mut todo: Vec<(u64, u64, Vec<usize>)> = by.into_iter().map(|(at, l)| (at, m.files[l[0]].len, l)).collect();
    todo.sort_unstable_by_key(|x| x.0);
    // magkakatabi: isang hiling lang, hanggang 12 MB
    let mut runs: Vec<Vec<(u64, u64, Vec<usize>)>> = vec![];
    for x in todo {
        match runs.last_mut() {
            Some(r) if r.last().is_some_and(|l| l.0 + l.1 == x.0) && x.0 + x.1 - r[0].0 <= 12 << 20 => r.push(x),
            _ => runs.push(vec![x]),
        }
    }
    runs.reverse();
    let queue = Mutex::new(runs);
    let fail: Mutex<Option<String>> = Mutex::new(None);
    let url = src.pak(&m.version);
    // totoong puwesto ng pak pagkatapos ng redirect ng GitHub; nag-e-expire kaya kinukuha ulit kapag pumalya
    let real: Mutex<Option<Arc<str>>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let net = agent(None);
                loop {
                    if p.stopped() || fail.lock().unwrap().is_some() {
                        return;
                    }
                    let Some(run) = queue.lock().unwrap().pop() else { return };
                    let mut left = run;
                    let mut tries = 0;
                    while !left.is_empty() {
                        let before = left.len();
                        let r = pull(&net, &url, &real, m, &new, &mut left, p);
                        if p.stopped() {
                            return;
                        }
                        if let Err(e) = r {
                            tries = if left.len() < before { 1 } else { tries + 1 };
                            *real.lock().unwrap() = None;
                            if tries > 6 || e.starts_with('!') {
                                fail.lock().unwrap().get_or_insert(e.trim_start_matches('!').to_string());
                                return;
                            }
                            std::thread::sleep(Duration::from_millis(400 << tries.min(4)));
                        }
                    }
                }
            });
        }
    });
    if p.stopped() {
        return Err("Itinigil.".into());
    }
    if let Some(e) = fail.into_inner().unwrap() {
        return Err(e);
    }
    let text = serde_json::to_vec(m).map_err(|e| e.to_string())?;
    let tmp = dir.join(STAGE).join("ready.tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, dir.join(STAGE).join("ready"))).map_err(|e| format!("Hindi makasulat sa folder ng laro: {e}"))
}
/// Isang hiling para sa magkakatabing files; inaalis sa `left` ang bawat natapos.
fn pull(net: &ureq::Agent, url: &str, real: &Mutex<Option<Arc<str>>>, m: &Manifest, new: &Path, left: &mut Vec<(u64, u64, Vec<usize>)>, p: &Progress) -> Result<(), String> {
    let cut = || "Naputol ang internet. Subukan ulit; itutuloy lang ang natitira.".to_string();
    let (from, to) = (left[0].0, left.last().map_or(0, |l| l.0 + l.1));
    let to_url = real.lock().unwrap().clone().unwrap_or_else(|| url.into());
    let r = net.get(&*to_url).header("Range", format!("bytes={from}-{}", to.max(1) - 1)).call().map_err(|_| cut())?;
    let status = r.status().as_u16();
    if status != 206 && !(status == 200 && from == 0) {
        return Err(if status == 404 { "!Wala ang file ng update sa GitHub.".into() } else { format!("Hindi makuha ang update (error {status}).") });
    }
    {
        use ureq::ResponseExt;
        *real.lock().unwrap() = Some(r.get_uri().to_string().into());
    }
    let mut body = r.into_body().into_reader();
    while let Some((_, len, files)) = left.first().cloned() {
        let mut b = vec![0; len as usize];
        let mut at = 0;
        while at < b.len() {
            if p.stopped() {
                return Ok(());
            }
            let end = (at + (1 << 16)).min(b.len());
            match body.read(&mut b[at..end]) {
                Ok(n) if n > 0 => {
                    at += n;
                    p.done.fetch_add(n as u64, Ordering::Relaxed);
                }
                _ => {
                    p.done.fetch_sub(at as u64, Ordering::Relaxed);
                    return Err(cut());
                }
            }
        }
        let f = &m.files[files[0]];
        let x = unpack(f.how, &b, f.size);
        let Some(x) = x.ok().filter(|x| x.len() as u64 == f.size && hash(x) == f.hash) else {
            p.done.fetch_sub(len, Ordering::Relaxed);
            return Err("Sira ang na-download. Subukan ulit.".into());
        };
        for i in files {
            let q = place(new, &m.files[i].path);
            let tmp = q.with_extension("part");
            let put = || -> std::io::Result<()> {
                std::fs::create_dir_all(q.parent().unwrap_or(new))?;
                std::fs::write(&tmp, &x)?;
                std::fs::rename(&tmp, &q)
            };
            put().map_err(|e| format!("!Hindi makasulat sa disk: {e}"))?;
        }
        left.remove(0);
    }
    Ok(())
}

/// Ilipat ang isang file; umuulit nang saglit dahil sa Windows ay hinahawakan minsan ng antivirus.
fn shift(a: &Path, b: &Path) -> std::io::Result<()> {
    if let Some(d) = b.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut last = Ok(());
    for k in 0..12 {
        last = std::fs::rename(a, b);
        if last.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(40 * k));
    }
    last
}
/// Ilagay ang mga na-download sa totoong puwesto. Totoo kapag may ikinabit. Ligtas ulitin kung naputol sa gitna.
/// Ang luma ay inililipat muna (pwede iyon kahit tumatakbo ang .exe), saka binubura sa susunod na bukas.
pub fn apply(dir: &Path) -> Result<bool, String> {
    let st = dir.join(STAGE);
    let Ok(b) = std::fs::read(st.join("ready")) else { return Ok(false) };
    let m = Manifest::read(&b)?;
    let (new, old) = (st.join("new"), st.join("old"));
    std::fs::remove_dir_all(&old).ok();
    let mut list: Vec<&File> = m.files.iter().filter(|f| place(&new, &f.path).is_file()).collect();
    // huli ang mga program: kapag naputol, ang lumang laro pa rin ang magtutuloy nito
    list.sort_by_key(|f| (f.exec, f.path == EXE));
    for f in list {
        let (a, b, o) = (place(&new, &f.path), place(dir, &f.path), place(&old, &f.path));
        let had = b.exists();
        if had {
            shift(&b, &o).map_err(|e| format!("Hindi mapalitan ang {}: {e}", f.path))?;
        }
        if let Err(e) = shift(&a, &b) {
            if had {
                shift(&o, &b).ok();
            }
            return Err(format!("Hindi mailagay ang {}: {e}", f.path));
        }
        #[cfg(unix)]
        if f.exec {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&b, std::fs::Permissions::from_mode(0o755)).ok();
        }
    }
    if let Some(was) = installed(dir) {
        let keep: HashSet<&str> = m.files.iter().map(|f| f.path.as_str()).collect();
        for f in was.files.iter().filter(|f| !keep.contains(f.path.as_str())) {
            shift(&place(dir, &f.path), &place(&old, &f.path)).ok();
        }
    }
    std::fs::write(dir.join(LIST), &b).map_err(|e| e.to_string())?;
    std::fs::remove_file(st.join("ready")).map_err(|e| e.to_string())?;
    clean(dir);
    Ok(true)
}
/// Burahin ang mga tira ng nakaraang update. Hindi ginagalaw ang mga na-download na hindi pa tapos.
pub fn clean(dir: &Path) {
    let st = dir.join(STAGE);
    std::fs::remove_dir_all(st.join("old")).ok();
    if st.is_dir() && !st.join("ready").exists() {
        // wala nang laman ang `new`: tapos na
        let empty = |d: &Path| -> bool { walk(d).is_empty() };
        if empty(&st.join("new")) {
            std::fs::remove_dir_all(st.join("new")).ok();
        }
        std::fs::remove_dir(&st).ok();
    }
}
/// Lahat ng file sa ilalim ng `d`.
pub fn walk(d: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut dirs = vec![d.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => dirs.push(e.path()),
                Ok(_) => out.push(e.path()),
                _ => {}
            }
        }
    }
    out
}
/// Folder ng tumatakbong laro, kung doon nga nakalagay ang assets nito.
pub fn home() -> Option<PathBuf> {
    let d = std::env::current_exe().ok()?.parent()?.to_path_buf();
    d.join("assets").is_dir().then_some(d)
}
/// "12.3 MB"
pub fn mb(b: u64) -> String {
    let m = b as f64 / 1_048_576.0;
    if m < 10.0 { format!("{m:.1} MB") } else { format!("{m:.0} MB") }
}
