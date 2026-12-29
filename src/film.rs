//! What a hidden Roblox Player shows just now, as moving pictures. `rbx` keeps each one on a desktop of its own, `live-…`, that no screen
//! shows. A thread goes there and asks Windows for the window's picture again and again; the newest is handed over. It only looks: no input,
//! no hook, and it ends by itself soon after nobody has asked for it any more.
//! And which programs agents have open where nobody sees them (`hidden`). Such a game is filmed only on the owner's desktop, beside the screen.
//! On another desktop Windows does not put windows together: what a game draws through Vulkan never gets into its own there, and we would be
//! handed old memory instead, with whatever stood on the screen before.
use crate::data::{bought, now};
use std::ffi::c_void;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::System::StationsAndDesktops::*;
use windows::Win32::System::Threading::{
    GetCurrentThreadId, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

/// So long it goes on after it was last asked for.
const LEASE: i64 = 3000;
/// So the desktops begin that `rbx` makes. The game's window among those of its program: two others only show where one types.
const ROBLOX: &str = "live-";
/// The one on the screen.
const SCREEN: &str = "Default";
const CLASS: &str = "WINDOWSCLIENT";

pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

#[derive(Default)]
struct Share {
    until: AtomicI64,
    /// How wide it is shown, in the screen's pixels, and how long one picture stands at least, in ms.
    wide: AtomicU32,
    pace: AtomicU32,
    new: Mutex<Option<Pixels>>,
}

pub struct Film {
    share: Arc<Share>,
    run: JoinHandle<()>,
    began: i64,
    /// When the newest picture came.
    pub at: i64,
}

impl Film {
    /// `game`: one from a shop, else a Roblox Player. `told` is called from its thread when there is a new picture and the last one was taken.
    /// `false`: that did not get through.
    pub fn new(pid: u32, game: bool, told: impl Fn() -> bool + Send + 'static) -> Self {
        let share = Arc::<Share>::default();
        share.until.store(now() + LEASE, Relaxed);
        let its = share.clone();
        let run = std::thread::spawn(move || film(pid, game, &its, &told));
        Film { share, run, began: now(), at: 0 }
    }
    pub fn want(&self, wide: u32, a_second: u32) {
        self.share.wide.store(wide, Relaxed);
        self.share.pace.store(1000 / a_second, Relaxed);
        self.share.until.store(now() + LEASE, Relaxed);
    }
    /// It is not to be looked at any more, from the next picture on.
    pub fn stop(&self) {
        self.share.until.store(0, Relaxed);
    }
    pub fn take(&mut self) -> Option<Pixels> {
        let new = self.share.new.lock().ok()?.take();
        self.at = new.as_ref().map_or(self.at, |_| now());
        new
    }
    /// It has ended, and may be tried again. One that waits for a client that hangs has not: there is never a second one beside it.
    pub fn over(&self) -> bool {
        self.run.is_finished() && now() - self.began > 2000
    }
    /// It gives pictures.
    pub fn runs(&self) -> bool {
        now() - self.at < LEASE && !self.run.is_finished()
    }
}

fn film(pid: u32, game: bool, share: &Share, told: &dyn Fn() -> bool) {
    if game {
        // Looked up anew: the number may be another program's by now.
        if program(pid).is_some_and(|p| bought(&p.0).is_some()) {
            let find = || windows().into_iter().find(|w| w.1 == pid && large(w.0) && beside(w.0));
            on(SCREEN, || find().map(|w| look(w.0, &|| beside(w.0), share, told)));
        }
        return;
    }
    for name in desktops().iter().filter(|n| n.starts_with(ROBLOX)) {
        let find = || windows().into_iter().find(|w| w.1 == pid && class(w.0) == CLASS);
        if on(name, || find().map(|w| look(w.0, &|| true, share, told))).flatten().is_some() {
            return;
        }
    }
}

/// The programs with a large window that no screen shows: their number, where they lie, when they began, and whether they can be filmed. What
/// can be seen on the screen is the owner's own.
pub fn hidden() -> Vec<(u32, String, i64, bool)> {
    let mut all = vec![];
    for name in desktops().iter().filter(|n| !n.starts_with(ROBLOX)) {
        let its = |w: &(HWND, u32)| large(w.0) && (name != SCREEN || beside(w.0));
        let here = || windows().into_iter().filter(its).map(|w| (w.1, name == SCREEN));
        all.extend(on(name, || here().collect::<Vec<_>>()).unwrap_or_default());
    }
    all.sort();
    all.dedup_by_key(|w| w.0);
    let one = |(pid, film)| program(pid).map(|(path, since)| (pid, path, since, film));
    all.into_iter().filter_map(one).collect()
}
/// What Windows itself puts beside a window is small, and so is a minimised one.
fn large(w: HWND) -> bool {
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(w, &mut r) };
    r.right - r.left >= 320 && r.bottom - r.top >= 200
}
/// No part of it is on a screen.
/// shortcut: a virtual screen counts as one, so a game on it is not shown. Ask EnumDisplayDevices once agents use that again.
fn beside(w: HWND) -> bool {
    unsafe { MonitorFromWindow(w, MONITOR_DEFAULTTONULL) }.is_invalid()
}

/// Does `what` on that desktop: Windows says nothing of a window to a thread that is not there.
fn on<T>(desk: &str, what: impl FnOnce() -> T) -> Option<T> {
    let access = DESKTOP_READOBJECTS.0 | DESKTOP_ENUMERATE.0;
    unsafe {
        let own = GetThreadDesktop(GetCurrentThreadId()).ok()?;
        // Never made, only opened.
        let desk = OpenDesktopW(&HSTRING::from(desk), Default::default(), false, access).ok()?;
        let done = SetThreadDesktop(desk).is_ok().then(what);
        let _ = SetThreadDesktop(own);
        let _ = CloseDesktop(desk);
        done
    }
}

/// The names of `rbx`'s hold the number of an account: they go nowhere.
fn desktops() -> Vec<String> {
    extern "system" fn one(name: PCWSTR, all: LPARAM) -> BOOL {
        let all = unsafe { &mut *(all.0 as *mut Vec<String>) };
        all.extend(unsafe { name.to_string() });
        true.into()
    }
    let mut all = vec![];
    unsafe {
        let _ =
            EnumDesktopsW(GetProcessWindowStation().ok(), Some(one), LPARAM(&raw mut all as isize));
    }
    all
}

/// What can be seen on this thread's desktop, the topmost first, and whose it is.
fn windows() -> Vec<(HWND, u32)> {
    extern "system" fn one(w: HWND, all: LPARAM) -> BOOL {
        let mut whose = 0;
        unsafe {
            GetWindowThreadProcessId(w, Some(&mut whose));
            if IsWindowVisible(w).as_bool() {
                (*(all.0 as *mut Vec<(HWND, u32)>)).push((w, whose));
            }
        }
        true.into()
    }
    let mut all = vec![];
    let _ = unsafe { EnumWindows(Some(one), LPARAM(&raw mut all as isize)) };
    all
}
fn class(w: HWND) -> String {
    let mut name = [0; 32];
    let long = unsafe { GetClassNameW(w, &mut name) } as usize;
    String::from_utf16_lossy(&name[..long])
}
/// Where a program lies, and when it began.
fn program(pid: u32) -> Option<(String, i64)> {
    let (mut path, mut long) = ([0; 1024], 1024);
    let [mut began, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    unsafe {
        let its = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (name, to) = (PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()));
        let named = QueryFullProcessImageNameW(its, name, to, &mut long);
        let timed = GetProcessTimes(its, &mut began, &mut ended, &mut kernel, &mut user);
        let _ = CloseHandle(its);
        named.and(timed).ok()?;
    }
    // Windows counts tenths of a millionth of a second since 1601.
    let since = u64::from(began.dwHighDateTime) << 32 | u64::from(began.dwLowDateTime);
    let path = String::from_utf16_lossy(&path[..long as usize]);
    Some((path, (since / 10_000) as i64 - 11_644_473_600_000))
}

/// As long as it `may`.
fn look(w: HWND, may: &dyn Fn() -> bool, share: &Share, told: &dyn Fn() -> bool) {
    let mut paper = None;
    while now() < share.until.load(Relaxed) && may() {
        let begun = Instant::now();
        let Ok(new) = shot(w, &mut paper, share.wide.load(Relaxed)) else { return };
        // A client that hung may have kept us past the end.
        if now() < share.until.load(Relaxed) {
            let put = |new| share.new.lock().map(|mut place| std::mem::replace(&mut *place, new));
            // Told without holding the place, and if that fails, with the next picture again.
            if matches!(put(Some(new)), Ok(None)) && !told() {
                let _ = put(None);
            }
        }
        let pace = Duration::from_millis(share.pace.load(Relaxed) as u64);
        std::thread::sleep(pace.saturating_sub(begun.elapsed()).max(Duration::from_millis(5)));
    }
}

/// What Windows draws the window on.
struct Paper {
    on: HDC,
    map: HBITMAP,
    dots: *const u32,
    size: (i32, i32),
}
impl Paper {
    fn new(size: (i32, i32)) -> Result<Self> {
        let head = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size.0,
            biHeight: -size.1, // top row first
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let info = BITMAPINFO { bmiHeader: head, ..Default::default() };
        unsafe {
            let on = CreateCompatibleDC(None);
            let mut dots = std::ptr::null_mut::<c_void>();
            let map = CreateDIBSection(Some(on), &info, DIB_RGB_COLORS, &mut dots, None, 0);
            let paper = Paper { on, map: map.unwrap_or_default(), dots: dots.cast(), size };
            if dots.is_null() {
                return Err(E_FAIL.into());
            }
            SelectObject(on, paper.map.into());
            Ok(paper)
        }
    }
}
impl Drop for Paper {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.on);
            let _ = DeleteObject(self.map.into());
        }
    }
}

/// What the window shows, without its frame. Its size is asked each time: a job may change it.
fn shot(w: HWND, paper: &mut Option<Paper>, wide: u32) -> Result<Pixels> {
    let (mut out, mut inside, mut corner) = (RECT::default(), RECT::default(), POINT::default());
    unsafe {
        GetWindowRect(w, &mut out)?;
        GetClientRect(w, &mut inside)?;
        let _ = ClientToScreen(w, &mut corner);
    }
    let size = (out.right - out.left, out.bottom - out.top);
    let (x, y) = ((corner.x - out.left).max(0), (corner.y - out.top).max(0));
    let (cw, ch) = (inside.right.min(size.0 - x), inside.bottom.min(size.1 - y));
    if cw < 1 || ch < 1 {
        return Err(E_FAIL.into()); // minimised or gone
    }
    if paper.as_ref().is_none_or(|p| p.size != size) {
        *paper = None;
        *paper = Some(Paper::new(size)?);
    }
    let Some(paper) = paper else { return Err(E_FAIL.into()) };
    unsafe {
        // PW_RENDERFULLCONTENT: also what the graphics card draws.
        PrintWindow(w, paper.on, PRINT_WINDOW_FLAGS(2)).ok()?;
        let _ = GdiFlush();
        let dots = std::slice::from_raw_parts(paper.dots, (size.0 * size.1) as usize);
        let at = |v: i32| v as usize;
        Ok(small(&dots[at(y * size.0 + x)..], at(size.0), (at(cw), at(ch)), at(wide as i32)))
    }
}

/// The picture as many times smaller as still covers `wide`: each dot is the middle of those it stands for. `row`: from one row to the next.
fn small(from: &[u32], row: usize, (w, h): (usize, usize), wide: usize) -> Pixels {
    let k = (w / wide.max(1)).clamp(1, 8).min(h);
    let (w, h, n) = (w / k, h / k, (k * k) as u32);
    let mut bgra = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        if k == 1 {
            let line = &from[y * row..y * row + w];
            bgra.extend(line.iter().flat_map(|dot| (dot | 0xff00_0000).to_le_bytes()));
            continue;
        }
        for x in 0..w {
            let mut sum = [0; 3];
            for line in 0..k {
                let at = (y * k + line) * row + x * k;
                for dot in &from[at..at + k] {
                    let [b, g, r, _] = dot.to_le_bytes();
                    sum = [sum[0] + b as u32, sum[1] + g as u32, sum[2] + r as u32];
                }
            }
            bgra.extend(sum.map(|s| (s / n) as u8));
            bgra.push(255);
        }
    }
    Pixels { w: w as u32, h: h as u32, bgra }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    /// A window as the client's, on a desktop as `rbx` makes them: its inside is seen, and nobody looks any more soon after the last wish.
    #[test]
    fn a_window_on_another_desktop_is_filmed() {
        extern "system" fn plain(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        let (ready, there) = channel();
        std::thread::spawn(move || unsafe {
            let name = HSTRING::from(format!("live-test-{}", std::process::id()));
            let all = GENERIC_ALL.0;
            let desk =
                CreateDesktopW(&name, PCWSTR::null(), None, Default::default(), all, None).unwrap();
            SetThreadDesktop(desk).unwrap();
            let class = HSTRING::from(CLASS);
            let how = WNDCLASSW {
                lpfnWndProc: Some(plain),
                lpszClassName: PCWSTR(class.as_ptr()),
                hbrBackground: CreateSolidBrush(COLORREF(0x0010_20f0)),
                ..Default::default()
            };
            RegisterClassW(&how);
            let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
            let title = w!("Roblox");
            CreateWindowExW(
                Default::default(),
                &class,
                title,
                style,
                0,
                0,
                640,
                400,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            ready.send(()).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        });
        there.recv().unwrap();
        let (tell, told) = channel();
        // As a game it is none: neither from a shop nor beside the screen.
        let game = Film::new(std::process::id(), true, || panic!("filmed"));
        let mut film = Film::new(std::process::id(), false, move || tell.send(()).is_ok());
        film.want(200, 15);
        // The first ones may come before it has drawn itself.
        let red = |p: &Pixels| {
            let edge = (p.w * 2 * 4) as usize..(p.w * (p.h - 2) * 4) as usize;
            p.bgra[edge].chunks(4).all(|d| d == [0x10, 0x20, 0xf0, 255])
        };
        let good = (0..40).any(|_| {
            told.recv_timeout(Duration::from_secs(5)).unwrap();
            film.take().is_some_and(|p| (200..400).contains(&p.w) && red(&p))
        });
        assert!(good && film.runs() && game.run.join().is_ok());
        let end = Instant::now();
        while !film.run.is_finished() {
            assert!(end.elapsed() < Duration::from_secs(6), "it goes on although nobody looks");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!film.runs());
    }
}
