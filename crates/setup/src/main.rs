//! Maliit na installer: kinukuha ang laro mula sa GitHub Releases, isang file bawat piraso, at itinutuloy kapag naputol.
//! Windows: may bintana, shortcut at uninstall. Linux: sa terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]
use patch::{Manifest, Plan, Progress, Source};
use std::path::Path;
use std::sync::Mutex;

#[cfg(windows)]
mod bintana;

/// Yugto ng pag-install; binabasa ng screen.
#[derive(Clone, Debug, PartialEq)]
pub enum Yugto {
    Hanap,
    /// Handa: bersyon, laki ng download at laki sa disk ng bagong install.
    Handa(String, u64, u64),
    Tingin,
    Kuha,
    Kabit,
    Tapos,
    Mali(String),
}
pub struct Trabaho {
    pub y: Mutex<Yugto>,
    pub m: Mutex<Option<Manifest>>,
    pub p: Progress,
    pub src: Source,
}
impl Trabaho {
    pub fn new() -> Trabaho {
        Trabaho { y: Mutex::new(Yugto::Hanap), m: Mutex::new(None), p: Progress::default(), src: Source::default() }
    }
    pub fn set(&self, y: Yugto) {
        *self.y.lock().unwrap() = y;
    }
    pub fn hanap(&self) {
        self.set(Yugto::Hanap);
        match patch::latest(&self.src) {
            Ok(Some(m)) => {
                let mut seen = std::collections::HashSet::new();
                let down = m.files.iter().filter(|f| seen.insert(f.at)).map(|f| f.len).sum();
                let disk = m.files.iter().map(|f| f.size).sum();
                let y = Yugto::Handa(m.version.clone(), down, disk);
                *self.m.lock().unwrap() = Some(m);
                self.set(y);
            }
            Ok(None) => self.set(Yugto::Mali("There is no version to download yet. Try again later.".into())),
            Err(e) => self.set(Yugto::Mali(e)),
        }
    }
    /// I-install o i-update ang folder.
    pub fn install(&self, dir: &Path) -> Result<Plan, String> {
        let m = self.m.lock().unwrap().clone().ok_or("No list yet.")?;
        self.p.stop.store(false, std::sync::atomic::Ordering::Relaxed);
        std::fs::create_dir_all(dir).map_err(|e| format!("Could not create the folder: {e}"))?;
        if !patch::writable(dir) {
            return Err("Cannot write to that folder. Choose another one, not Program Files.".into());
        }
        self.set(Yugto::Tingin);
        let plan = patch::plan(dir, &m, &self.p)?;
        self.set(Yugto::Kuha);
        patch::fetch(dir, &m, &plan, &self.src, &self.p)?;
        self.set(Yugto::Kabit);
        patch::apply(dir)?;
        Ok(plan)
    }
}

#[cfg(windows)]
fn main() {
    bintana::main();
}

#[cfg(not(windows))]
fn main() {
    use std::io::Write;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into()));
    let dir = std::env::args().nth(1).map_or_else(|| home.join("Games/Kampilan"), Into::into);
    let dir = std::path::absolute(&dir).unwrap_or(dir);
    let t = Arc::new(Trabaho::new());
    println!("KAMPILAN installer");
    t.hanap();
    match &*t.y.lock().unwrap() {
        Yugto::Handa(v, d, s) => println!("Version {v}: {} to download, {} on disk.\nFolder: {}", patch::mb(*d), patch::mb(*s), dir.display()),
        Yugto::Mali(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
        _ => {}
    }
    let w = t.clone();
    let work = std::thread::spawn(move || w.install(&dir).map(|p| (p, dir)));
    while !work.is_finished() {
        std::thread::sleep(std::time::Duration::from_millis(150));
        let (d, a) = (t.p.done.load(Ordering::Relaxed), t.p.all.load(Ordering::Relaxed));
        let what = match &*t.y.lock().unwrap() { Yugto::Tingin => "Checking   ", Yugto::Kuha => "Downloading", _ => "Installing " };
        let n = (t.p.part().clamp(0.0, 1.0) * 30.0) as usize;
        print!("\r{what}  [{}{}] {:3.0}%  {} / {}      ", "#".repeat(n), "-".repeat(30 - n), t.p.part().min(1.0) * 100.0, patch::mb(d), patch::mb(a));
        std::io::stdout().flush().ok();
    }
    match work.join().unwrap() {
        Ok((_, dir)) => {
            let apps = home.join(".local/share/applications");
            std::fs::create_dir_all(&apps).ok();
            let icon = dir.join("kampilan.png");
            std::fs::write(&icon, include_bytes!("../../../packaging/kampilan.png")).ok();
            std::fs::write(apps.join("kampilan.desktop"), format!("[Desktop Entry]\nType=Application\nName=Kampilan\nExec=\"{}\"\nPath={}\nIcon={}\nCategories=Game;\n", dir.join(patch::EXE).display(), dir.display(), icon.display())).ok();
            println!("\nDone. Run: {}", dir.join(patch::EXE).display());
        }
        Err(e) => {
            eprintln!("\n{e}\nRun this again to continue.");
            std::process::exit(1);
        }
    }
}
