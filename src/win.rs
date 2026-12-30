//! The few Windows functions Helm needs, declared by hand so the program
//! has no dependencies, plus small safe wrappers.
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use crate::config::{Config, MouseBtn};
use crate::engine::{Out, Pad};
use std::ffi::c_void;
use std::mem::{size_of, transmute, zeroed};
use std::ptr::{null, null_mut};

pub type H = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RECT { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)]
pub struct MSG { pub hwnd: H, pub msg: u32, pub wp: usize, pub lp: isize, pub time: u32, pub pt: POINT, pub private: u32 }
#[repr(C)]
struct MONITORINFO { size: u32, monitor: RECT, work: RECT, flags: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct MOUSEINPUT { dx: i32, dy: i32, data: u32, flags: u32, time: u32, extra: usize }
#[repr(C)]
#[derive(Clone, Copy)]
struct KEYBDINPUT { vk: u16, scan: u16, flags: u32, time: u32, extra: usize }
#[repr(C)]
#[derive(Clone, Copy)]
union INPUTU { mi: MOUSEINPUT, ki: KEYBDINPUT }
#[repr(C)]
#[derive(Clone, Copy)]
struct INPUT { kind: u32, u: INPUTU }
#[repr(C)]
pub struct PAINTSTRUCT { pub dc: H, pub erase: i32, pub rc: RECT, pub restore: i32, pub inc: i32, pub reserved: [u8; 32] }
#[repr(C)]
pub struct WNDCLASSW { pub style: u32, pub proc: unsafe extern "system" fn(H, u32, usize, isize) -> isize, pub cls_extra: i32, pub wnd_extra: i32, pub inst: H, pub icon: H, pub cursor: H, pub brush: H, pub menu: *const u16, pub name: *const u16 }
#[repr(C)]
pub struct NOTIFYICONDATAW { pub size: u32, pub hwnd: H, pub id: u32, pub flags: u32, pub msg: u32, pub icon: H, pub tip: [u16; 128], pub state: u32, pub mask: u32, pub info: [u16; 256], pub version: u32, pub title: [u16; 64], pub info_flags: u32, pub guid: [u32; 4], pub balloon: H }

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(c: *const WNDCLASSW) -> u16;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
    pub fn CreateWindowExW(ex: u32, cls: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: H) -> H;
    pub fn DestroyWindow(h: H) -> i32;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageW(m: *mut MSG, h: H, a: u32, b: u32) -> i32;
    pub fn DispatchMessageW(m: *const MSG) -> isize;
    pub fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
    pub fn PostQuitMessage(c: i32);
    pub fn SetForegroundWindow(h: H) -> i32;
    pub fn CreatePopupMenu() -> H;
    pub fn AppendMenuW(m: H, flags: u32, id: usize, s: *const u16) -> i32;
    pub fn TrackPopupMenu(m: H, flags: u32, x: i32, y: i32, r: i32, h: H, rc: *const RECT) -> i32;
    pub fn DestroyMenu(m: H) -> i32;
    pub fn GetCursorPos(p: *mut POINT) -> i32;
    pub fn CreateIcon(inst: H, w: i32, h: i32, planes: u8, bits: u8, and: *const u8, xor: *const u8) -> H;
    pub fn SetProcessDpiAwarenessContext(v: isize) -> i32;
    pub fn LoadCursorW(inst: H, name: *const u16) -> H;
    pub fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, hh: i32, flags: u32) -> i32;
    pub fn ShowWindow(h: H, cmd: i32) -> i32;
    pub fn InvalidateRect(h: H, r: *const RECT, erase: i32) -> i32;
    pub fn GetClientRect(h: H, r: *mut RECT) -> i32;
    pub fn BeginPaint(h: H, p: *mut PAINTSTRUCT) -> H;
    pub fn EndPaint(h: H, p: *const PAINTSTRUCT) -> i32;
    pub fn DrawTextW(dc: H, s: *const u16, n: i32, r: *mut RECT, f: u32) -> i32;
    fn GetForegroundWindow() -> H;
    fn GetWindowThreadProcessId(h: H, pid: *mut u32) -> u32;
    fn GetClassNameW(h: H, s: *mut u16, n: i32) -> i32;
    fn GetWindowRect(h: H, r: *mut RECT) -> i32;
    fn GetWindowLongW(h: H, i: i32) -> i32;
    fn IsWindowVisible(h: H) -> i32;
    fn IsIconic(h: H) -> i32;
    fn MonitorFromWindow(h: H, f: u32) -> H;
    fn GetMonitorInfoW(m: H, i: *mut MONITORINFO) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn SendInput(n: u32, i: *const INPUT, size: i32) -> u32;
    fn MapVirtualKeyW(c: u32, t: u32) -> u32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: H) -> H;
    pub fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    pub fn SelectObject(dc: H, o: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn DeleteDC(dc: H) -> i32;
    pub fn GetStockObject(i: i32) -> H;
    pub fn CreateSolidBrush(c: u32) -> H;
    pub fn SetBkMode(dc: H, m: i32) -> i32;
    pub fn SetTextColor(dc: H, c: u32) -> u32;
    pub fn RoundRect(dc: H, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    pub fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, it: u32, ul: u32, so: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, face: *const u16) -> H;
    pub fn BitBlt(dst: H, x: i32, y: i32, w: i32, h: i32, src: H, sx: i32, sy: i32, rop: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(s: *const u16) -> H;
    pub fn CreateMutexW(a: H, own: i32, name: *const u16) -> H;
    pub fn GetLastError() -> u32;
    pub fn CreateEventW(a: H, manual: i32, init: i32, name: *const u16) -> H;
    pub fn SetEvent(h: H) -> i32;
    fn CreateWaitableTimerExW(a: H, n: *const u16, flags: u32, access: u32) -> H;
    fn SetWaitableTimer(h: H, due: *const i64, period: i32, f: H, a: H, resume: i32) -> i32;
    fn WaitForMultipleObjects(n: u32, h: *const H, all: i32, ms: u32) -> u32;
    fn LoadLibraryExW(s: *const u16, f: H, flags: u32) -> H;
    fn GetProcAddress(m: H, s: *const u8) -> H;
    fn OpenProcess(a: u32, inherit: i32, pid: u32) -> H;
    fn CloseHandle(h: H) -> i32;
    fn QueryFullProcessImageNameW(h: H, f: u32, s: *mut u16, n: *mut u32) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(m: u32, d: *const NOTIFYICONDATAW) -> i32;
    fn ShellExecuteW(h: H, op: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> H;
    fn SHQueryUserNotificationState(s: *mut i32) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegSetKeyValueW(k: isize, sub: *const u16, name: *const u16, kind: u32, data: *const c_void, n: u32) -> i32;
    fn RegDeleteKeyValueW(k: isize, sub: *const u16, name: *const u16) -> i32;
    fn RegGetValueW(k: isize, sub: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, n: *mut u32) -> i32;
}

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn shell_open(target: &str) {
    unsafe { ShellExecuteW(null_mut(), w("open").as_ptr(), w(target).as_ptr(), null(), null(), 1) };
}

// ---------------------------------------------------------------- waiting

/// Sleeps accurately to about 1 ms, and wakes at once when `quit` is set.
pub struct Sleeper { quit: H, timer: H }
impl Sleeper {
    pub fn new(quit: H) -> Sleeper {
        const ALL: u32 = 0x1F0003;
        unsafe {
            let mut timer = CreateWaitableTimerExW(null_mut(), null(), 2, ALL);
            if timer.is_null() {
                timer = CreateWaitableTimerExW(null_mut(), null(), 0, ALL);
            }
            Sleeper { quit, timer }
        }
    }
    /// Returns true when it is time to quit.
    pub fn sleep(&self, ms: u32) -> bool {
        let due = -(ms as i64) * 10_000;
        unsafe {
            SetWaitableTimer(self.timer, &due, 0, null_mut(), null_mut(), 0);
            // The timeout is only a safety net should the timer ever fail.
            WaitForMultipleObjects(2, [self.quit, self.timer].as_ptr(), 0, ms + 100) == 0
        }
    }
}

// ------------------------------------------------------------- controller

#[repr(C)]
#[derive(Default)]
struct XSTATE { packet: u32, buttons: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
type GetState = unsafe extern "system" fn(u32, *mut XSTATE) -> u32;

pub struct XInput { get: Option<GetState>, slot: Option<u32> }
impl XInput {
    pub fn load() -> XInput {
        unsafe {
            // 0x800 = System32 only
            let m = LoadLibraryExW(w("XInput1_4.dll").as_ptr(), null_mut(), 0x800);
            let p = if m.is_null() { m } else { GetProcAddress(m, c"XInputGetState".as_ptr().cast()) };
            XInput { get: (!p.is_null()).then(|| transmute::<H, GetState>(p)), slot: None }
        }
    }
    /// Reads the current controller, looking for one if there is none.
    pub fn read(&mut self) -> Option<Pad> {
        let get = self.get?;
        let slots = match self.slot { Some(s) => s..s + 1, None => 0..4 };
        for s in slots {
            let mut x = XSTATE::default();
            if unsafe { get(s, &mut x) } == 0 {
                self.slot = Some(s);
                return Some(Pad { buttons: x.buttons, lt: x.lt, rt: x.rt, lx: x.lx, ly: x.ly, rx: x.rx, ry: x.ry });
            }
        }
        self.slot = None;
        None
    }
}

// ----------------------------------------------------------------- output

fn mouse(flags: u32, dx: i32, dy: i32, data: i32) -> INPUT {
    INPUT { kind: 0, u: INPUTU { mi: MOUSEINPUT { dx, dy, data: data as u32, flags, time: 0, extra: 0 } } }
}

fn key(vk: u16, down: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, 0) } as u16;
    let ext = matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B | 0x5D | 0xA6..=0xB3);
    let flags = if ext { 1 } else { 0 } | if down { 0 } else { 2 };
    INPUT { kind: 1, u: INPUTU { ki: KEYBDINPUT { vk, scan, flags, time: 0, extra: 0 } } }
}

/// Moves are absolute, so Windows' own pointer acceleration is not added on
/// top of the stick curve, and `speed` means the same on every PC.
fn move_by(dx: i32, dy: i32) -> INPUT {
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        let v = [76, 77, 78, 79].map(|i| GetSystemMetrics(i));
        let norm = |pos: i32, start: i32, len: i32| {
            let q = (pos - start).clamp(0, (len - 1).max(0)) as i64;
            ((q * 65536 + 32768) / len.max(1) as i64) as i32
        };
        mouse(0x0001 | 0x8000 | 0x4000, norm(p.x + dx, v[0], v[2]), norm(p.y + dy, v[1], v[3]), 0)
    }
}

/// Screen height relative to 1080p, so speed feels the same at any resolution.
pub fn screen_scale() -> f32 {
    (unsafe { GetSystemMetrics(1) } as f32 / 1080.0).clamp(0.5, 4.0)
}

pub fn send(events: &[Out]) {
    let mut inputs = vec![];
    for e in events {
        inputs.push(match e {
            Out::Move(x, y) => move_by(*x, *y),
            Out::Wheel(n) => mouse(0x0800, 0, 0, *n),
            Out::HWheel(n) => mouse(0x1000, 0, 0, *n),
            Out::Button(b, down) => {
                let f = match b { MouseBtn::Left => 0x02, MouseBtn::Right => 0x08, MouseBtn::Middle => 0x20 };
                mouse(if *down { f } else { f * 2 }, 0, 0, 0)
            }
            Out::Key(vk, down) => key(*vk, *down),
            Out::Run(cmd) => {
                shell_open(cmd);
                continue;
            }
            Out::Char(c) => {
                // Typed as text (KEYEVENTF_UNICODE), whatever the keyboard layout
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    for up in [0, 2] {
                        inputs.push(INPUT { kind: 1, u: INPUTU { ki: KEYBDINPUT { vk: 0, scan: *u, flags: 4 | up, time: 0, extra: 0 } } });
                    }
                }
                continue;
            }
            Out::Toggle | Out::Keyboard => continue,
        });
    }
    if !inputs.is_empty() {
        unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    }
}

// --------------------------------------------------------- game detection

/// Parts of Windows that cover the whole screen but are never games.
const SHELL: [&str; 10] = [
    "explorer.exe", "searchhost.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe",
    "shellhost.exe", "lockapp.exe", "textinputhost.exe", "screenclippinghost.exe",
    "snippingtool.exe", "osk.exe",
];

pub fn is_shell(exe: &str) -> bool {
    SHELL.contains(&exe)
}

/// The screen the window is on, without the taskbar.
pub fn work_area(h: H) -> RECT {
    unsafe {
        let mut mi: MONITORINFO = zeroed();
        mi.size = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(h, 1), &mut mi);
        mi.work
    }
}

pub fn foreground() -> H {
    unsafe { GetForegroundWindow() }
}

/// Lower-case program name of the window's process, or "" if unknown.
pub fn exe_of(h: H) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let p = OpenProcess(0x1000, 0, pid);
        if p.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 1024];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(p);
        if ok == 0 {
            return String::new();
        }
        let s = String::from_utf16_lossy(&buf[..n as usize]);
        s.rsplit('\\').next().unwrap_or("").to_lowercase()
    }
}

/// True if the window covers its whole monitor, taskbar included.
pub fn covers_monitor(h: H) -> bool {
    unsafe {
        if h.is_null() || IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return false;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(h, cls.as_mut_ptr(), 64).max(0) as usize;
        if matches!(String::from_utf16_lossy(&cls[..n]).as_str(), "Progman" | "WorkerW") {
            return false;
        }
        // A normal maximized window can also cover the monitor when the
        // taskbar auto-hides, but it still has its resize frame.
        const MAXIMIZED: i32 = 0x0100_0000;
        const THICKFRAME: i32 = 0x0004_0000;
        let style = GetWindowLongW(h, -16);
        if style & MAXIMIZED != 0 && style & THICKFRAME != 0 {
            return false;
        }
        let mut r = RECT::default();
        let mut mi: MONITORINFO = zeroed();
        mi.size = size_of::<MONITORINFO>() as u32;
        if GetWindowRect(h, &mut r) == 0 || GetMonitorInfoW(MonitorFromWindow(h, 2), &mut mi) == 0 {
            return false;
        }
        let m = mi.monitor;
        r.l <= m.l && r.t <= m.t && r.r >= m.r && r.b >= m.b
    }
}

pub fn is_game(h: H, exe: &str, c: &Config) -> bool {
    if h.is_null() || is_shell(exe) {
        return false;
    }
    if c.games.iter().any(|g| g == exe) {
        return true;
    }
    if c.not_games.iter().any(|g| g == exe) {
        return false;
    }
    let mut state = 0;
    // 3 = a program is running in exclusive Direct3D fullscreen
    let exclusive = unsafe { SHQueryUserNotificationState(&mut state) } == 0 && state == 3;
    exclusive || covers_monitor(h)
}

// ----------------------------------------------------- start with Windows

const HKCU: isize = 0x8000_0001u32 as i32 as isize;
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKCU, w(RUN).as_ptr(), w("Helm").as_ptr(), 2, null_mut(), null_mut(), null_mut()) == 0 }
}

pub fn set_autostart(on: bool) {
    unsafe {
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            let v = w(&format!("\"{}\"", exe.display()));
            RegSetKeyValueW(HKCU, w(RUN).as_ptr(), w("Helm").as_ptr(), 1, v.as_ptr().cast(), v.len() as u32 * 2);
        } else {
            RegDeleteKeyValueW(HKCU, w(RUN).as_ptr(), w("Helm").as_ptr());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_sizes_match_windows() {
        assert_eq!(size_of::<INPUT>(), 40);
        assert_eq!(size_of::<NOTIFYICONDATAW>(), 976);
        assert_eq!(size_of::<MSG>(), 48);
        assert_eq!(size_of::<XSTATE>(), 16);
        assert_eq!(size_of::<PAINTSTRUCT>(), 72);
    }

    /// Uses fully transparent, click-through windows, so nothing is visible.
    #[test]
    fn fullscreen_detection() {
        unsafe {
            SetProcessDpiAwarenessContext(-4);
            let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
            let make = |style: u32, w_: i32, h: i32| {
                CreateWindowExW(0x0800_0000 | 0x0008_0000 | 0x20 | 0x80, w("STATIC").as_ptr(), null(),
                    style | 0x1000_0000, 0, 0, w_, h, null_mut(), null_mut(), null_mut(), null_mut())
            };
            let c = Config::parse("games = windowed.exe");
            let full = make(0x8000_0000, sw, sh);
            let small = make(0x8000_0000, sw / 2, sh / 2);
            assert!(covers_monitor(full));
            assert!(!covers_monitor(small));
            assert!(is_game(full, "somegame.exe", &c));
            assert!(!is_game(full, "chrome.exe", &c));
            assert!(!is_game(full, "explorer.exe", &c));
            assert!(is_game(small, "windowed.exe", &c));
            assert!(exe_of(full).ends_with(".exe"));
            DestroyWindow(full);
            DestroyWindow(small);
        }
    }

    /// Nudges the real pointer and puts it back.
    #[test]
    fn real_pointer_moves_exactly() {
        unsafe {
            SetProcessDpiAwarenessContext(-4);
            let mut a = POINT::default();
            GetCursorPos(&mut a);
            let d = if a.x > 200 { -37 } else { 37 };
            send(&[Out::Move(d, 0)]);
            std::thread::sleep(std::time::Duration::from_millis(30));
            let mut b = POINT::default();
            GetCursorPos(&mut b);
            send(&[Out::Move(-d, 0)]);
            assert_eq!((b.x - a.x, b.y - a.y), (d, 0));
        }
    }
}
