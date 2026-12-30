//! Bintana ng installer sa Windows. Sariling guhit ang lahat maliban sa kahon ng folder.
use crate::{Trabaho, Yugto};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Controls::EM_SETREADONLY;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const APP: &str = "Kampilan";
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kampilan";
const UNINSTALL: &str = "uninstall.exe";
/// Laki ng loob sa 96 dpi.
const W: i32 = 620;
const H: i32 = 372;

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const fn rgb(r: u32, g: u32, b: u32) -> COLORREF {
    r | g << 8 | b << 16
}
const DILIM: COLORREF = rgb(17, 23, 20);
const KAHON: COLORREF = rgb(33, 42, 37);
const GINTO: COLORREF = rgb(201, 150, 46);
const PAPEL: COLORREF = rgb(238, 234, 222);
const MALABO: COLORREF = rgb(150, 156, 148);
const PULA: COLORREF = rgb(240, 120, 96);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pindot {
    Folder,
    Shortcut,
    Gawa,
    Tigil,
}
struct App {
    t: Arc<Trabaho>,
    edit: HWND,
    big: HFONT,
    mid: HFONT,
    small: HFONT,
    dark: HBRUSH,
    dpi: i32,
    hot: Option<Pindot>,
    short: bool,
    busy: bool,
    shown: (Yugto, u64, bool),
    /// Bilis ng download.
    speed: f32,
    last: u64,
}
thread_local!(static A: RefCell<Option<App>> = const { RefCell::new(None) });

fn folder(id: i32) -> PathBuf {
    let mut b = [0u16; MAX_PATH as usize];
    let ok = unsafe { SHGetFolderPathW(null_mut(), id, null_mut(), 0, b.as_mut_ptr()) } == 0;
    if ok { PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)])) } else { PathBuf::new() }
}
fn say(owner: HWND, text: &str, style: MESSAGEBOX_STYLE) -> i32 {
    unsafe { MessageBoxW(owner, w(text).as_ptr(), w(APP).as_ptr(), style) }
}
/// Nabuksan na dati? Doon ulit.
fn before() -> Option<PathBuf> {
    let mut b = [0u16; 1024];
    let mut n = std::mem::size_of_val(&b) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, w(KEY).as_ptr(), w("InstallLocation").as_ptr(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr().cast(), &mut n) };
    let s = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
    (r == 0 && !s.is_empty()).then(|| s.into())
}

pub fn main() {
    let a: Vec<std::ffi::OsString> = std::env::args_os().collect();
    match a.get(1).and_then(|x| x.to_str()) {
        Some("--uninstall") => return ask_remove(),
        Some("--burahin") => return remove(Path::new(a.get(2).map_or("".as_ref(), |x| x.as_os_str()))),
        // tahimik: para sa pagsubok at sa mga script
        Some("--tahimik") => {
            let dir = a.get(2).map_or_else(place, PathBuf::from);
            let t = Trabaho::new();
            t.hanap();
            let r = t.install(&dir).and_then(|p| finish(&dir, &t, true).map(|_| p));
            if let Err(e) = &r {
                std::fs::write(dir.join("setup-error.txt"), e).ok();
            }
            std::process::exit(r.is_err() as i32);
        }
        _ => {}
    }
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let font = include_bytes!("../../../assets/fonts/display.ttf");
        let body = include_bytes!("../../../assets/fonts/body.ttf");
        let mut n = 0;
        AddFontMemResourceEx(font.as_ptr().cast(), font.len() as u32, null(), &mut n);
        AddFontMemResourceEx(body.as_ptr().cast(), body.len() as u32, null(), &mut n);
        let h = GetModuleHandleW(null());
        let class = w("KampilanSetup");
        let icon = LoadIconW(h, 1 as _);
        RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, style: CS_HREDRAW | CS_VREDRAW, lpfnWndProc: Some(proc), hInstance: h, hIcon: icon, hIconSm: icon, hCursor: LoadCursorW(null_mut(), IDC_ARROW), hbrBackground: null_mut(), lpszClassName: class.as_ptr(), lpszMenuName: null(), cbClsExtra: 0, cbWndExtra: 0 });
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let win = CreateWindowExW(0, class.as_ptr(), w("Kampilan Setup").as_ptr(), style, CW_USEDEFAULT, CW_USEDEFAULT, W, H, null_mut(), null_mut(), h, null());
        let dpi = (GetDpiForWindow(win) as i32).max(96);
        let k = |v: i32| v * dpi / 96;
        let mut r = RECT { left: 0, top: 0, right: k(W), bottom: k(H) };
        windows_sys::Win32::UI::HiDpi::AdjustWindowRectExForDpi(&mut r, style, 0, 0, dpi as u32);
        let (ww, hh) = (r.right - r.left, r.bottom - r.top);
        let (sx, sy) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        SetWindowPos(win, null_mut(), (sx - ww) / 2, (sy - hh) / 2, ww, hh, SWP_NOZORDER);
        let mk = |name: &str, px: i32, weight: i32| CreateFontW(-k(px), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, w(name).as_ptr());
        let (big, mid, small) = (mk("Anton", 58, 400), mk("Fira Sans", 17, 400), mk("Fira Sans", 14, 400));
        let edit = CreateWindowExW(0, w("EDIT").as_ptr(), w(&place().to_string_lossy()).as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32, k(46), k(171), k(410), k(22), win, null_mut(), h, null());
        SendMessageW(edit, WM_SETFONT, mid as usize, 1);
        let t = Arc::new(Trabaho::new());
        let x = t.clone();
        std::thread::spawn(move || x.hanap());
        A.with(|a| *a.borrow_mut() = Some(App { t, edit, big, mid, small, dark: CreateSolidBrush(KAHON), dpi, hot: None, short: true, busy: false, shown: (Yugto::Tapos, 0, false), speed: 0.0, last: 0 }));
        SetTimer(win, 1, 100, None);
        ShowWindow(win, SW_SHOW);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(win, &m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}
fn place() -> PathBuf {
    before().unwrap_or_else(|| folder(CSIDL_LOCAL_APPDATA as i32).join("Programs").join(APP))
}

impl App {
    fn rect(&self, p: Pindot) -> RECT {
        let (x, y, w, h) = match p {
            Pindot::Folder => (478, 162, 108, 40),
            Pindot::Shortcut => (34, 216, 300, 26),
            Pindot::Gawa => (34, 296, 260, 48),
            Pindot::Tigil => (if matches!(*self.t.y.lock().unwrap(), Yugto::Tapos) { 306 } else { 34 }, 296, 130, 48),
        };
        let k = |v: i32| v * self.dpi / 96;
        RECT { left: k(x), top: k(y), right: k(x + w), bottom: k(y + h) }
    }
    fn list(&self) -> Vec<Pindot> {
        match *self.t.y.lock().unwrap() {
            Yugto::Hanap => vec![Pindot::Folder, Pindot::Shortcut],
            Yugto::Handa(..) | Yugto::Mali(_) => vec![Pindot::Folder, Pindot::Shortcut, Pindot::Gawa],
            Yugto::Tingin | Yugto::Kuha => vec![Pindot::Tigil],
            Yugto::Kabit => vec![],
            Yugto::Tapos => vec![Pindot::Gawa, Pindot::Tigil],
        }
    }
    fn dir(&self) -> PathBuf {
        let mut b = [0u16; 1024];
        let n = unsafe { GetWindowTextW(self.edit, b.as_mut_ptr(), 1024) };
        PathBuf::from(String::from_utf16_lossy(&b[..n.max(0) as usize]).trim())
    }
    unsafe fn paint(&self, dc: HDC) {
        unsafe {
            let k = |v: i32| v * self.dpi / 96;
            let fill = |r: RECT, c: COLORREF| {
                let b = CreateSolidBrush(c);
                FillRect(dc, &r, b);
                DeleteObject(b);
            };
            let bx = |x: i32, y: i32, w: i32, h: i32| RECT { left: k(x), top: k(y), right: k(x + w), bottom: k(y + h) };
            let text = |s: &str, f: HFONT, c: COLORREF, mut r: RECT, how: DRAW_TEXT_FORMAT| {
                SelectObject(dc, f);
                SetTextColor(dc, c);
                DrawTextW(dc, w(s).as_ptr(), -1, &mut r, how | DT_NOPREFIX);
            };
            SetBkMode(dc, TRANSPARENT as i32);
            fill(bx(0, 0, W, H), DILIM);
            fill(bx(0, 0, W, 4), GINTO);
            text("KAMPILAN", self.big, PAPEL, bx(32, 12, 400, 84), DT_LEFT | DT_SINGLELINE);
            let y = self.t.y.lock().unwrap().clone();
            let sub = match &y {
                Yugto::Hanap => "Hinahanap ang pinakabagong bersyon...".into(),
                Yugto::Handa(v, d, s) => format!("Bersyon {v}      Download: {}      Sa disk: {}", patch::mb(*d), patch::mb(*s)),
                _ => self.t.m.lock().unwrap().as_ref().map_or(String::new(), |m| format!("Bersyon {}", m.version)),
            };
            text(&sub, self.mid, GINTO, bx(34, 100, 552, 24), DT_LEFT | DT_SINGLELINE);
            text("Ilalagay sa folder na ito", self.small, MALABO, bx(34, 138, 300, 20), DT_LEFT | DT_SINGLELINE);
            fill(bx(34, 162, 436, 40), KAHON);
            let can = self.list();
            for p in &can {
                let r = self.rect(*p);
                let hot = self.hot == Some(*p);
                match p {
                    Pindot::Shortcut => {
                        let b = bx(34, 218, 20, 20);
                        fill(b, if self.short { GINTO } else { KAHON });
                        if self.short {
                            // tsek na dalawang guhit
                            let pen = CreatePen(PS_SOLID, k(3), DILIM);
                            let old = SelectObject(dc, pen);
                            MoveToEx(dc, k(38), k(228), null_mut());
                            LineTo(dc, k(42), k(233));
                            LineTo(dc, k(50), k(223));
                            SelectObject(dc, old);
                            DeleteObject(pen);
                        }
                        text("Shortcut sa Desktop", self.mid, PAPEL, bx(64, 216, 260, 24), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                    }
                    _ => {
                        let strong = *p == Pindot::Gawa;
                        fill(r, match (strong, hot) { (true, false) => rgb(150, 108, 24), (true, true) => rgb(186, 138, 38), (false, false) => KAHON, _ => rgb(52, 64, 57) });
                        let s = match (p, &y) {
                            (Pindot::Folder, _) => "Palitan",
                            (Pindot::Tigil, Yugto::Tapos) => "Isara",
                            (Pindot::Tigil, _) => "Kanselahin",
                            (_, Yugto::Tapos) => "LARUIN NA",
                            (_, Yugto::Mali(_)) => "SUBUKAN ULIT",
                            _ if self.dir().join(patch::EXE).is_file() => "I-UPDATE O AYUSIN",
                            _ => "I-INSTALL",
                        };
                        text(s, self.mid, PAPEL, r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    }
                }
            }
            let (d, all) = (self.t.p.done.load(Ordering::Relaxed), self.t.p.all.load(Ordering::Relaxed));
            let part = self.t.p.part().clamp(0.0, 1.0);
            let line = match &y {
                Yugto::Tingin => format!("Tinitingnan ang mga file...  {:.0}%", part * 100.0),
                Yugto::Kuha if d >= all => "Tinatapos...".into(),
                Yugto::Kuha => {
                    let left = all.saturating_sub(d) as f32 / self.speed.max(1.0);
                    let left = if self.speed < 1000.0 || left > 5999.0 { String::new() } else if left > 59.0 { format!("      {:.0} minuto pa", (left / 60.0).ceil()) } else { format!("      {:.0} segundo pa", left.ceil()) };
                    format!("{:.0}%      {} / {}      {}/s{left}", part * 100.0, patch::mb(d), patch::mb(all), patch::mb(self.speed as u64))
                }
                Yugto::Kabit => "Inilalagay sa puwesto...".into(),
                Yugto::Tapos => "Tapos na! Ang susunod na update ay nasa loob na ng laro.".into(),
                Yugto::Mali(e) => e.clone(),
                _ => String::new(),
            };
            if matches!(y, Yugto::Tingin | Yugto::Kuha | Yugto::Kabit) {
                fill(bx(34, 224, 552, 14), KAHON);
                let done = if y == Yugto::Kabit { 1.0 } else { part };
                let mut r = bx(34, 224, 552, 14);
                r.right = r.left + ((r.right - r.left) as f32 * done) as i32;
                fill(r, GINTO);
            }
            text(&line, self.mid, if matches!(y, Yugto::Mali(_)) { PULA } else { PAPEL }, bx(34, 248, 552, 44), DT_LEFT | DT_WORDBREAK);
        }
    }
}

unsafe extern "system" fn proc(win: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(win, &mut ps);
                let mut r: RECT = std::mem::zeroed();
                GetClientRect(win, &mut r);
                // sa hiwalay na larawan muna, para walang kisap
                let mem = CreateCompatibleDC(dc);
                let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
                let old = SelectObject(mem, bmp);
                A.with(|a| if let Some(a) = &*a.borrow() { a.paint(mem) });
                BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
                SelectObject(mem, old);
                DeleteObject(bmp);
                DeleteDC(mem);
                EndPaint(win, &ps);
                return 0;
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
                let dc = wp as HDC;
                SetTextColor(dc, PAPEL);
                SetBkColor(dc, KAHON);
                return A.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.dark as LRESULT)).unwrap_or(0));
            }
            WM_TIMER => {
                let mut draw = false;
                A.with(|a| {
                    if let Some(a) = &mut *a.borrow_mut() {
                        let d = a.t.p.done.load(Ordering::Relaxed);
                        a.speed += (d.saturating_sub(a.last) as f32 * 10.0 - a.speed) * 0.12;
                        a.last = d;
                        let y = a.t.y.lock().unwrap().clone();
                        let old = a.dir().join(patch::EXE).is_file();
                        let now = (y, d, old);
                        draw = now != a.shown;
                        let lock = matches!(now.0, Yugto::Tingin | Yugto::Kuha | Yugto::Kabit | Yugto::Tapos);
                        if lock != a.busy {
                            a.busy = lock;
                            SendMessageW(a.edit, EM_SETREADONLY, lock as usize, 0);
                            InvalidateRect(a.edit, null(), 1);
                        }
                        a.shown = now;
                    }
                });
                if draw {
                    InvalidateRect(win, null(), 0);
                }
                return 0;
            }
            WM_MOUSEMOVE | 0x02A3 => {
                // 0x02A3 = WM_MOUSELEAVE
                let hit = if msg == WM_MOUSEMOVE { find(lp) } else { None };
                let changed = A.with(|a| a.borrow_mut().as_mut().is_some_and(|a| std::mem::replace(&mut a.hot, hit) != hit));
                if changed {
                    InvalidateRect(win, null(), 0);
                }
                if msg == WM_MOUSEMOVE {
                    TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: win, dwHoverTime: 0 });
                }
                return 0;
            }
            WM_LBUTTONUP => {
                if let Some(p) = find(lp) {
                    press(win, p);
                }
                return 0;
            }
            WM_CLOSE => {
                let busy = A.with(|a| a.borrow().as_ref().is_some_and(|a| matches!(*a.t.y.lock().unwrap(), Yugto::Tingin | Yugto::Kuha | Yugto::Kabit)));
                if busy && say(win, "Hindi pa tapos ang pag-install. Isara na?\n\nItutuloy lang ang natitira kapag binuksan ulit.", MB_YESNO | MB_ICONQUESTION) != IDYES {
                    return 0;
                }
                DestroyWindow(win);
                return 0;
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
        DefWindowProcW(win, msg, wp, lp)
    }
}
fn find(lp: LPARAM) -> Option<Pindot> {
    let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16 & 0xFFFF) as i16 as i32);
    A.with(|a| a.borrow().as_ref().and_then(|a| a.list().into_iter().find(|p| { let r = a.rect(*p); x >= r.left && x < r.right && y >= r.top && y < r.bottom })))
}

fn press(win: HWND, p: Pindot) {
    let Some((t, edit, short, dir)) = A.with(|a| a.borrow().as_ref().map(|a| (a.t.clone(), a.edit, a.short, a.dir()))) else { return };
    let y = t.y.lock().unwrap().clone();
    match (p, y) {
        (Pindot::Folder, _) => {
            if let Some(d) = browse(win) {
                // sariling folder palagi, para hindi mahalo ang mga file sa iba
                let d = if d.file_name().is_some_and(|n| n.eq_ignore_ascii_case(APP)) || d.join(patch::EXE).is_file() { d } else { d.join(APP) };
                unsafe { SetWindowTextW(edit, w(&d.to_string_lossy()).as_ptr()) };
            }
        }
        (Pindot::Shortcut, _) => A.with(|a| if let Some(a) = a.borrow_mut().as_mut() { a.short = !a.short }),
        (Pindot::Tigil, Yugto::Tapos) => unsafe { _ = DestroyWindow(win) },
        (Pindot::Tigil, _) => t.p.stop.store(true, Ordering::Relaxed),
        (Pindot::Gawa, Yugto::Tapos) => {
            if std::process::Command::new(dir.join(patch::EXE)).current_dir(&dir).spawn().is_ok() {
                unsafe { DestroyWindow(win) };
            }
        }
        (Pindot::Gawa, _) => {
            if !dir.is_absolute() {
                say(win, "Pumili ng buong landas ng folder, gaya ng D:\\Games\\Kampilan.", MB_ICONWARNING);
                return;
            }
            // may listahan na ba? (Mali: baka walang internet kanina)
            std::thread::spawn(move || {
                if t.m.lock().unwrap().is_none() {
                    t.hanap();
                    if t.m.lock().unwrap().is_none() {
                        return;
                    }
                }
                let need = t.m.lock().unwrap().as_ref().map_or(0, |m| m.files.iter().map(|f| f.size).sum::<u64>());
                if let Some(free) = free(&dir).filter(|f| !dir.join(patch::EXE).is_file() && *f < need + (200 << 20)) {
                    t.set(Yugto::Mali(format!("Kulang ang espasyo: {} ang kailangan, {} na lang ang libre.", patch::mb(need + (200 << 20)), patch::mb(free))));
                    return;
                }
                match t.install(&dir).and_then(|_| finish(&dir, &t, short)) {
                    Ok(()) => t.set(Yugto::Tapos),
                    Err(e) => {
                        if t.p.stop.load(Ordering::Relaxed) { t.hanap() } else { t.set(Yugto::Mali(e)) }
                    }
                }
            });
        }
    }
    unsafe { InvalidateRect(win, null(), 0) };
}
fn free(dir: &Path) -> Option<u64> {
    let up = dir.ancestors().find(|d| d.is_dir())?;
    let mut n = 0u64;
    (unsafe { GetDiskFreeSpaceExW(w(&up.to_string_lossy()).as_ptr(), &mut n, null_mut(), null_mut()) } != 0).then_some(n)
}
fn browse(win: HWND) -> Option<PathBuf> {
    unsafe {
        let title = w("Saan ilalagay ang Kampilan?");
        let mut b: BROWSEINFOW = std::mem::zeroed();
        b.hwndOwner = win;
        b.lpszTitle = title.as_ptr();
        b.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
        let id = SHBrowseForFolderW(&b);
        if id.is_null() {
            return None;
        }
        let mut p = [0u16; MAX_PATH as usize];
        let ok = SHGetPathFromIDListW(id, p.as_mut_ptr()) != 0;
        CoTaskMemFree(id.cast());
        ok.then(|| PathBuf::from(String::from_utf16_lossy(&p[..p.iter().position(|c| *c == 0).unwrap_or(0)])))
    }
}

fn links() -> [PathBuf; 2] {
    [folder(CSIDL_PROGRAMS as i32).join("Kampilan.lnk"), folder(CSIDL_DESKTOPDIRECTORY as i32).join("Kampilan.lnk")]
}
/// Shortcuts, uninstall, at ang tala sa Settings > Apps.
fn finish(dir: &Path, t: &Trabaho, desktop: bool) -> Result<(), String> {
    let exe = dir.join(patch::EXE);
    for (k, l) in links().iter().enumerate() {
        if k == 1 && !desktop {
            continue;
        }
        if let Ok(mut s) = mslnk::ShellLink::new(&exe) {
            s.set_working_dir(Some(dir.to_string_lossy().into_owned()));
            s.set_icon_location(Some(exe.to_string_lossy().into_owned()));
            std::fs::create_dir_all(l.parent().unwrap_or(dir)).ok();
            s.create_lnk(l).ok();
        }
    }
    let un = dir.join(UNINSTALL);
    if let Ok(me) = std::env::current_exe().and_then(std::fs::canonicalize) && !std::fs::canonicalize(&un).is_ok_and(|u| u == me) {
        std::fs::copy(me, &un).ok();
    }
    let m = t.m.lock().unwrap();
    let (version, size) = m.as_ref().map_or((String::new(), 0), |m| (m.version.clone(), m.files.iter().map(|f| f.size).sum::<u64>() / 1024));
    unsafe {
        let mut k: HKEY = null_mut();
        if RegCreateKeyExW(HKEY_CURRENT_USER, w(KEY).as_ptr(), 0, null(), 0, KEY_WRITE, null(), &mut k, null_mut()) != 0 {
            return Ok(());
        }
        let text = |n: &str, v: &str| { let v = w(v); RegSetValueExW(k, w(n).as_ptr(), 0, REG_SZ, v.as_ptr().cast(), v.len() as u32 * 2); };
        let num = |n: &str, v: u32| { RegSetValueExW(k, w(n).as_ptr(), 0, REG_DWORD, (&v as *const u32).cast(), 4); };
        text("DisplayName", APP);
        text("DisplayVersion", &version);
        text("Publisher", "Mendylivium");
        text("DisplayIcon", &exe.to_string_lossy());
        text("InstallLocation", &dir.to_string_lossy());
        text("UninstallString", &format!("\"{}\" --uninstall", un.display()));
        num("EstimatedSize", size as u32);
        num("NoModify", 1);
        num("NoRepair", 1);
        RegCloseKey(k);
    }
    Ok(())
}

/// Hindi mabubura ng program ang sarili: lumipat muna sa Temp.
fn ask_remove() {
    let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).filter(|d| d.join(patch::LIST).is_file()) else {
        say(null_mut(), "Hindi mahanap ang listahan ng files ng laro.", MB_ICONWARNING);
        return;
    };
    if say(null_mut(), &format!("Alisin ang Kampilan?\n\n{}", dir.display()), MB_YESNO | MB_ICONQUESTION) != IDYES {
        return;
    }
    let tmp = std::env::temp_dir().join("kampilan-uninstall.exe");
    let me = std::env::current_exe().unwrap_or_default();
    if std::fs::copy(me, &tmp).is_ok() {
        std::process::Command::new(tmp).arg("--burahin").arg(&dir).current_dir(std::env::temp_dir()).spawn().ok();
    }
}
/// Ang mga file lang na inilagay ng installer ang binubura.
fn remove(dir: &Path) {
    let quiet = std::env::var_os("KMP_TAHIMIK").is_some();
    std::thread::sleep(std::time::Duration::from_millis(800));
    let Some(m) = patch::installed(dir) else { return };
    // bukas pa ba ang laro? Hindi mabubura ang tumatakbong .exe
    let exe = dir.join(patch::EXE);
    if exe.exists() && std::fs::remove_file(&exe).is_err() {
        if !quiet { say(null_mut(), "Isara muna ang laro, saka subukan ulit.", MB_ICONWARNING); }
        return;
    }
    for f in &m.files {
        std::fs::remove_file(f.path.split('/').fold(dir.to_path_buf(), |d, p| d.join(p))).ok();
    }
    std::fs::remove_dir_all(dir.join("update")).ok();
    for n in [patch::LIST, UNINSTALL, "crash.txt"] {
        std::fs::remove_file(dir.join(n)).ok();
    }
    // mga folder na wala nang laman, mula sa pinakamalalim
    let mut dirs: Vec<PathBuf> = m.files.iter().filter_map(|f| f.path.rsplit_once('/').map(|x| x.0)).flat_map(|d| Path::new(d).ancestors().filter(|a| !a.as_os_str().is_empty()).map(|a| dir.join(a)).collect::<Vec<_>>()).collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    dirs.dedup();
    for d in dirs.iter().map(|d| d.as_path()).chain([dir]) {
        std::fs::remove_dir(d).ok();
    }
    for l in links() {
        std::fs::remove_file(l).ok();
    }
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, w(KEY).as_ptr()) };
    if !quiet { say(null_mut(), "Naalis na ang Kampilan. Salamat sa paglalaro!", MB_ICONINFORMATION); }
}
