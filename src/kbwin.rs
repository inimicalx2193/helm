//! The on-screen keyboard's window. It never takes focus, so typing goes to
//! whatever program you were using.

use crate::keys::{Keyboard, Kind, ShiftState, HINT, UNITS};
use crate::win::*;
use crate::{with_keyboard, WM_KEYS};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};

static WINDOW: AtomicIsize = AtomicIsize::new(0);
static SHOWN: AtomicBool = AtomicBool::new(false);
static HOVER: AtomicIsize = AtomicIsize::new(-1);

pub unsafe fn create(inst: H) {
    let name = w("HelmKeys");
    RegisterClassW(&WNDCLASSW {
        style: 0, proc: wndproc, cls_extra: 0, wnd_extra: 0, inst, icon: null_mut(),
        cursor: LoadCursorW(null_mut(), 32512 as *const u16), brush: null_mut(), menu: null(), name: name.as_ptr(),
    });
    // Topmost, tool window, never activated
    let h = CreateWindowExW(0x8 | 0x80 | 0x0800_0000, name.as_ptr(), name.as_ptr(), 0x8000_0000,
        0, 0, 10, 10, null_mut(), null_mut(), inst, null_mut());
    WINDOW.store(h as isize, SeqCst);
}

/// Tells the window to show, hide or redraw to match the keyboard. Any thread.
pub fn refresh() {
    unsafe { PostMessageW(WINDOW.load(SeqCst) as H, WM_KEYS, 0, 0) };
}

fn key_rect(width: i32, x: i32, row: usize, kw: i32) -> RECT {
    let (pad, gap) = (width / 60, (width / 300).max(1));
    let inner = width - pad * 2;
    let rh = inner * 2 / UNITS;
    RECT {
        l: pad + inner * x / UNITS + gap,
        t: pad + rh * row as i32 + gap,
        r: pad + inner * (x + kw) / UNITS - gap,
        b: pad + rh * (row as i32 + 1) - gap,
    }
}

fn height(width: i32) -> i32 {
    key_rect(width, 0, 4, 2).b + width / 60 + width / 28
}

fn hit(k: &Keyboard, width: i32, x: i32, y: i32) -> Option<(usize, usize)> {
    for (r, row) in k.rows.iter().enumerate() {
        for (c, key) in row.iter().enumerate() {
            let q = key_rect(width, key.x, r, key.w);
            if x >= q.l && x < q.r && y >= q.t && y < q.b {
                return Some((r, c));
            }
        }
    }
    None
}

unsafe fn show(h: H) {
    let a = work_area(foreground());
    let width = ((a.r - a.l) * 62 / 100).max(600).min(a.r - a.l);
    let hh = height(width);
    let x = a.l + (a.r - a.l - width) / 2;
    let margin = (a.b - a.t) / 40;
    let mut y = a.b - hh - margin;
    // The pointer is usually on the text box just clicked: do not cover it.
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    if p.y > y - margin && p.x >= x && p.x < x + width {
        y = a.t + margin;
    }
    SetWindowPos(h, -1isize as H, x, y, width, hh, 0x0010 | 0x0040);
}

unsafe fn paint(h: H) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(h, &mut rc);
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, rc.r, rc.b);
    let old_bmp = SelectObject(mem, bmp);
    let old_pen = SelectObject(mem, GetStockObject(8)); // no outline
    SetBkMode(mem, 1);
    let font = |px: i32| {
        CreateFontW(-px, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe UI").as_ptr())
    };
    let (big, small) = (font(rc.r / 42), font(rc.r / 62));
    let old_font = SelectObject(mem, big);
    // Colours are 0xBBGGRR
    let fill = |r: &RECT, color: u32, round: i32| {
        let b = CreateSolidBrush(color);
        let old = SelectObject(mem, b);
        RoundRect(mem, r.l, r.t, r.r + 1, r.b + 1, round, round);
        SelectObject(mem, old);
        DeleteObject(b);
    };
    let text = |s: &str, r: &RECT, color: u32| {
        SetTextColor(mem, color);
        let mut r = *r;
        DrawTextW(mem, w(s).as_ptr(), -1, &mut r, 0x1 | 0x4 | 0x20 | 0x800);
    };
    fill(&RECT { l: -1, t: -1, r: rc.r + 1, b: rc.b + 1 }, 0x231E1C, 0);
    with_keyboard(|k| {
        let shifted = k.shift != ShiftState::Off;
        for (r, row) in k.rows.iter().enumerate() {
            for (c, key) in row.iter().enumerate() {
                let q = key_rect(rc.r, key.x, r, key.w);
                let on = match key.kind {
                    Kind::Shift => shifted,
                    Kind::Ctrl => k.ctrl,
                    _ => false,
                };
                let selected = k.sel == (r, c);
                let bg = if selected { 0x71CC2E } else if on { 0x9C6A2D } else { 0x40383A };
                fill(&q, bg, rc.r / 110);
                let label = match key.kind {
                    Kind::Char(a, b) if key.label.is_empty() => (if shifted { b } else { a }).to_string(),
                    Kind::Shift if k.shift == ShiftState::Lock => "CAPS".into(),
                    _ => key.label.to_string(),
                };
                SelectObject(mem, if label.chars().count() > 1 { small } else { big });
                text(&label, &q, if selected { 0x101010 } else { 0xF5F5F5 });
            }
        }
    });
    SelectObject(mem, small);
    let top = key_rect(rc.r, 0, 4, 2).b;
    text(HINT, &RECT { l: 0, t: top, r: rc.r, b: rc.b }, 0xB0A8A8);

    BitBlt(dc, 0, 0, rc.r, rc.b, mem, 0, 0, 0x00CC_0020);
    SelectObject(mem, old_font);
    SelectObject(mem, old_pen);
    SelectObject(mem, old_bmp);
    for o in [big, small, bmp] {
        DeleteObject(o);
    }
    DeleteDC(mem);
    EndPaint(h, &ps);
}

unsafe extern "system" fn wndproc(h: H, msg: u32, wp: usize, lp: isize) -> isize {
    let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
    let width = || {
        let mut rc = RECT::default();
        GetClientRect(h, &mut rc);
        rc.r
    };
    match msg {
        WM_KEYS => {
            let open = with_keyboard(|k| k.open);
            if open != SHOWN.swap(open, SeqCst) {
                if open {
                    HOVER.store(-1, SeqCst);
                    show(h);
                } else {
                    ShowWindow(h, 0);
                }
            }
            InvalidateRect(h, null(), 0);
        }
        0x000F => paint(h),
        0x0014 => return 1, // paint covers the background
        0x0021 => return 3, // clicked: do not activate
        // The mouse can be used too, by hover and click.
        0x0200 => {
            // Windows also sends this without any movement; ignore those.
            let before = HOVER.swap(lp, SeqCst);
            if before != lp && before != -1 {
                let w_ = width();
                let moved = with_keyboard(|k| match hit(k, w_, x, y) {
                    Some(s) if s != k.sel => {
                        k.sel = s;
                        true
                    }
                    _ => false,
                });
                if moved {
                    InvalidateRect(h, null(), 0);
                }
            }
        }
        0x0201 => {
            let w_ = width();
            let mut out = vec![];
            with_keyboard(|k| {
                if let Some(s) = hit(k, w_, x, y) {
                    k.press(s, &mut out);
                }
            });
            send(&out);
            refresh();
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicking_the_middle_of_each_key_hits_it() {
        let k = Keyboard::new();
        for width in [600, 1190, 2380] {
            for (r, row) in k.rows.iter().enumerate() {
                for (c, key) in row.iter().enumerate() {
                    let q = key_rect(width, key.x, r, key.w);
                    assert_eq!(hit(&k, width, (q.l + q.r) / 2, (q.t + q.b) / 2), Some((r, c)));
                }
            }
        }
    }
}
