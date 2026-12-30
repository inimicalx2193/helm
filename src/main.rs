//! Helm: use an Xbox controller as a mouse and keyboard on the desktop,
//! and stay completely out of the way while a game is in front.
#![windows_subsystem = "windows"]

mod config;
mod engine;
mod kbwin;
mod keys;
mod win;

use config::Config;
use engine::{Engine, Out};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Instant;
use win::*;

const ACTIVE: u32 = 0;
const GAME: u32 = 1;
const OFF: u32 = 2;
const NO_PAD: u32 = 3;

const WM_TRAY: u32 = 0x8001;
const WM_STATE: u32 = 0x8002;
pub const WM_KEYS: u32 = 0x8003;
/// Shows or hides the keyboard, as the tray menu does
const WM_KEYS_TOGGLE: u32 = 0x8004;

static STATE: AtomicU32 = AtomicU32::new(NO_PAD);
static ENABLED: AtomicBool = AtomicBool::new(true);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_MSG: AtomicU32 = AtomicU32::new(0);
/// Last real program in front, for the tray menu.
static LAST_APP: Mutex<String> = Mutex::new(String::new());
static KEYBOARD: Mutex<Option<keys::Keyboard>> = Mutex::new(None);
static ERRORS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn with_keyboard<T>(f: impl FnOnce(&mut keys::Keyboard) -> T) -> T {
    f(KEYBOARD.lock().unwrap().get_or_insert_with(keys::Keyboard::new))
}

fn open_keyboard(open: bool) {
    let changed = with_keyboard(|k| {
        let changed = k.open != open;
        if changed {
            k.set_open(open);
        }
        changed
    });
    if changed {
        kbwin::refresh();
    }
}

fn ini_path() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("Helm.ini")
}

fn load_config() -> Config {
    let path = ini_path();
    if !path.exists() {
        let _ = std::fs::write(&path, config::DEFAULT_INI.replace("\r\n", "\n").replace('\n', "\r\n"));
    }
    let bytes = std::fs::read(&path).unwrap_or_default();
    let c = Config::parse(&String::from_utf8_lossy(&bytes));
    *ERRORS.lock().unwrap() = c.errors.clone();
    c
}

fn set_state(s: u32) {
    if STATE.swap(s, SeqCst) != s {
        unsafe { PostMessageW(WINDOW.load(SeqCst) as H, WM_STATE, 0, 0) };
    }
}

/// Everything about the controller happens here, on its own thread.
fn poll_loop(quit: isize) {
    let sleeper = Sleeper::new(quit as H);
    let mtime = || std::fs::metadata(ini_path()).and_then(|m| m.modified()).ok();
    let mut raw = load_config();
    let mut stamp = mtime();
    let mut cfg = scaled(&raw);
    let mut xinput = XInput::load();
    let mut engine = Engine::default();
    let mut out = vec![];
    let mut game = false;
    let mut front: H = null_mut();
    let mut exe = String::new();
    let mut last = Instant::now();
    let (mut checked, mut housekeeping) = (last, last);

    loop {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;

        if (now - housekeeping).as_millis() >= 2000 {
            housekeeping = now;
            let m = mtime();
            if m != stamp {
                raw = load_config();
                stamp = m;
                front = null_mut(); // re-check the current program
            }
            cfg = scaled(&raw);
        }

        // Is a game in front? At once on a window switch, else 4x a second.
        let h = foreground();
        if h != front || (now - checked).as_millis() >= 250 {
            if h != front {
                exe = exe_of(h);
                if !exe.is_empty() && !is_shell(&exe) && exe != "helm.exe" {
                    LAST_APP.lock().unwrap().clone_from(&exe);
                }
            }
            front = h;
            checked = now;
            game = is_game(h, &exe, &raw);
        }

        let enabled = ENABLED.load(SeqCst);
        let ms = if game {
            // The controller is not even read here.
            engine.release_all(&mut out);
            open_keyboard(false);
            set_state(if enabled { GAME } else { OFF });
            250
        } else if let Some(pad) = xinput.read() {
            let mut pad = pad;
            if enabled {
                // While open, the keyboard gets most buttons. The sticks and
                // triggers keep working as the mouse.
                let (was, is, redraw) = with_keyboard(|k| {
                    let was = k.open;
                    let redraw = was && k.step(&pad, dt, &mut out);
                    (was, k.open, redraw)
                });
                if redraw {
                    kbwin::refresh();
                }
                if was && !is {
                    engine.release_all(&mut out); // B closed it: not also Esc
                }
                if was {
                    pad.buttons &= !keys::TAKES;
                }
            }
            let busy = engine.step(&cfg, &pad, dt, enabled, &mut out);
            if out.contains(&Out::Toggle) {
                ENABLED.store(!enabled, SeqCst);
                open_keyboard(false);
            }
            if out.contains(&Out::Keyboard) {
                open_keyboard(!with_keyboard(|k| k.open));
            }
            let enabled = ENABLED.load(SeqCst);
            set_state(if enabled { ACTIVE } else { OFF });
            match (busy, enabled) {
                (true, true) => 8,
                (false, true) => 16,
                (_, false) => 40,
            }
        } else {
            engine.release_all(&mut out);
            set_state(NO_PAD);
            2000
        };
        send(&out);
        out.clear();

        if sleeper.sleep(ms) {
            engine.release_all(&mut out);
            send(&out);
            return;
        }
    }
}

fn scaled(c: &Config) -> Config {
    let mut c = c.clone();
    c.speed *= screen_scale();
    c
}

// ------------------------------------------------------------------- tray

/// Draws a small gamepad, coloured by state.
fn make_icon(state: u32) -> H {
    let (r, g, b) = match state {
        ACTIVE => (46u8, 204u8, 113u8),
        GAME => (243, 156, 18),
        OFF => (231, 76, 60),
        _ => (150, 150, 150),
    };
    let mut px = vec![0u8; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..32 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let disc = |cx: f32, cy: f32, rad: f32| (fx - cx).hypot(fy - cy) <= rad;
            let body = disc(9.0, 16.0, 8.5) || disc(23.0, 16.0, 8.5)
                || ((9.0..23.0).contains(&fx) && (7.5..20.0).contains(&fy));
            let dpad = ((fx - 9.0).abs() < 1.5 && (fy - 15.0).abs() < 4.5)
                || ((fy - 15.0).abs() < 1.5 && (fx - 9.0).abs() < 4.5);
            let dots = disc(23.0, 11.5, 1.8) || disc(23.0, 18.5, 1.8) || disc(19.5, 15.0, 1.8) || disc(26.5, 15.0, 1.8);
            if body {
                let c = if dpad || dots { [255, 255, 255, 255] } else { [b, g, r, 255] };
                px[(y * 32 + x) * 4..][..4].copy_from_slice(&c);
            }
        }
    }
    let and = [0u8; 128];
    unsafe { CreateIcon(null_mut(), 32, 32, 1, 32, and.as_ptr(), px.as_ptr()) }
}

fn status_text() -> &'static str {
    match STATE.load(SeqCst) {
        ACTIVE => "controlling the PC",
        GAME => "paused for a game",
        OFF => "turned off",
        _ => "no controller found",
    }
}

fn tray(op: u32) -> bool {
    static ICONS: Mutex<[isize; 4]> = Mutex::new([0; 4]);
    unsafe {
        let mut d: NOTIFYICONDATAW = std::mem::zeroed();
        d.size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        d.hwnd = WINDOW.load(SeqCst) as H;
        d.id = 1;
        d.flags = 7; // message, icon, tooltip
        d.msg = WM_TRAY;
        let s = STATE.load(SeqCst) as usize;
        let mut icons = ICONS.lock().unwrap();
        if icons[s] == 0 {
            icons[s] = make_icon(s as u32) as isize;
        }
        d.icon = icons[s] as H;
        let tip = w(&format!("Helm: {}", status_text()));
        d.tip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(op, &d) != 0
    }
}

/// Adds or removes the program in one list, and takes it out of the other.
fn toggle_list(key: &str, other: &str, exe: &str) {
    let path = ini_path();
    let Ok(bytes) = std::fs::read(&path) else { return };
    let text = String::from_utf8_lossy(&bytes);
    let c = Config::parse(&text);
    let (mut a, mut b) = if key == "games" { (c.games, c.not_games) } else { (c.not_games, c.games) };
    if a.iter().any(|x| x == exe) {
        a.retain(|x| x != exe);
    } else {
        a.push(exe.to_string());
        b.retain(|x| x != exe);
    }
    let text = config::with_list(&config::with_list(&text, key, &a), other, &b);
    let _ = std::fs::write(&path, text);
}

unsafe fn show_menu(hwnd: H) {
    const GRAY: u32 = 1;
    const CHECK: u32 = 8;
    const SEP: u32 = 0x800;
    let m = CreatePopupMenu();
    let add = |flags: u32, id: usize, s: &str| {
        AppendMenuW(m, flags, id, w(&s.replace('&', "&&")).as_ptr());
    };
    let check = |on: bool| if on { CHECK } else { 0 };
    add(GRAY, 0, &format!("Helm: {}", status_text()));
    let errors = ERRORS.lock().unwrap().clone();
    for e in errors.iter().take(3) {
        add(GRAY, 0, &format!("Settings problem, {e}"));
    }
    add(SEP, 0, "");
    add(check(ENABLED.load(SeqCst)), 1, "Enabled (hold View + Menu)");
    let app = LAST_APP.lock().unwrap().clone();
    if !app.is_empty() {
        let c = Config::parse(&String::from_utf8_lossy(&std::fs::read(ini_path()).unwrap_or_default()));
        add(SEP, 0, "");
        add(check(c.games.contains(&app)), 2, &format!("Always pause for {app}"));
        add(check(c.not_games.contains(&app)), 3, &format!("Never pause for {app}"));
    }
    add(SEP, 0, "");
    add(check(with_keyboard(|k| k.open)), 7, "On-screen keyboard");
    add(0, 4, "Edit settings");
    add(check(autostart()), 5, "Start with Windows");
    add(0, 6, "Exit");

    let mut p = POINT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(hwnd); // so the menu closes when you click elsewhere
    let id = TrackPopupMenu(m, 0x0100 | 0x0080, p.x, p.y, 0, hwnd, null());
    DestroyMenu(m);
    match id {
        1 => {
            ENABLED.fetch_xor(true, SeqCst);
        }
        7 => open_keyboard(!with_keyboard(|k| k.open)),
        2 => toggle_list("games", "not_games", &app),
        3 => toggle_list("not_games", "games", &app),
        4 => shell_open(&ini_path().to_string_lossy()),
        5 => set_autostart(!autostart()),
        6 => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe extern "system" fn wndproc(h: H, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_TRAY if matches!(lp as u32, 0x0202 | 0x0205) => show_menu(h),
        WM_KEYS_TOGGLE => open_keyboard(!with_keyboard(|k| k.open)),
        WM_STATE => {
            tray(1);
        }
        2 => {
            tray(2);
            PostQuitMessage(0);
        }
        // Explorer restarted: put the icon back.
        m if m != 0 && m == TASKBAR_MSG.load(SeqCst) => {
            tray(0);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}

fn main() {
    unsafe {
        CreateMutexW(null_mut(), 0, w("Local\\Helm-single-instance").as_ptr());
        if GetLastError() == 183 {
            return; // already running
        }
        SetProcessDpiAwarenessContext(-4);
        let inst = GetModuleHandleW(null());
        let name = w("Helm");
        RegisterClassW(&WNDCLASSW {
            style: 0, proc: wndproc, cls_extra: 0, wnd_extra: 0, inst, icon: null_mut(),
            cursor: null_mut(), brush: null_mut(), menu: null(), name: name.as_ptr(),
        });
        TASKBAR_MSG.store(RegisterWindowMessageW(w("TaskbarCreated").as_ptr()), SeqCst);
        let hwnd = CreateWindowExW(0x80, name.as_ptr(), name.as_ptr(), 0x8000_0000, 0, 0, 0, 0, null_mut(), null_mut(), inst, null_mut());
        WINDOW.store(hwnd as isize, SeqCst);
        kbwin::create(inst);
        tray(0);

        let quit = CreateEventW(null_mut(), 1, 0, null()) as isize;
        let poller = std::thread::spawn(move || poll_loop(quit));
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
        }
        SetEvent(quit as H);
        let _ = poller.join(); // lets go of any held button first
    }
}
