//! Helm's own on-screen keyboard: layout, navigation and typing.
//! Windows' built-in one runs at a higher integrity level, so Windows discards
//! simulated clicks on it. Drawing lives in kbwin.rs.

use crate::engine::{Out, Pad};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Normal and shifted character
    Char(char, char),
    Vk(u16),
    Shift,
    Ctrl,
    Close,
}

pub struct Key {
    pub kind: Kind,
    pub label: &'static str,
    /// Position and width in half-key units
    pub x: i32,
    pub w: i32,
}

/// Every row is this wide.
pub const UNITS: i32 = 30;
const ROW_CHARS: [(&str, &str); 4] = [
    ("`1234567890-=", "~!@#$%^&*()_+"),
    ("qwertyuiop[]\\", "QWERTYUIOP{}|"),
    ("asdfghjkl;'", "ASDFGHJKL:\""),
    ("zxcvbnm,./", "ZXCVBNM<>?"),
];

fn layout() -> Vec<Vec<Key>> {
    use Kind::*;
    let edge: [(&[(Kind, &'static str, i32)], &[(Kind, &'static str, i32)]); 5] = [
        (&[], &[(Vk(0x08), "Bksp", 4)]),
        (&[(Vk(0x09), "Tab", 4)], &[]),
        (&[(Vk(0x1B), "Esc", 4)], &[(Vk(0x0D), "Enter", 4)]),
        (&[(Shift, "Shift", 5)], &[(Shift, "Shift", 5)]),
        (
            &[(Ctrl, "Ctrl", 4), (Char(' ', ' '), "Space", 11)],
            &[
                (Vk(0x25), "\u{2190}", 2),
                (Vk(0x26), "\u{2191}", 2),
                (Vk(0x28), "\u{2193}", 2),
                (Vk(0x27), "\u{2192}", 2),
                (Vk(0x2E), "Del", 3),
                (Close, "Close", 4),
            ],
        ),
    ];
    edge.iter()
        .enumerate()
        .map(|(r, (before, after))| {
            let chars = ROW_CHARS.get(r).copied().unwrap_or(("", ""));
            let middle = chars.0.chars().zip(chars.1.chars()).map(|(a, b)| (Char(a, b), "", 2));
            let mut x = 0;
            before
                .iter()
                .copied()
                .chain(middle)
                .chain(after.iter().copied())
                .map(|(kind, label, w)| {
                    let k = Key { kind, label, x, w };
                    x += w;
                    k
                })
                .collect()
        })
        .collect()
}

// Controller bits the keyboard takes over while it is open.
const UP: u16 = 0x0001;
const DOWN: u16 = 0x0002;
const LEFT: u16 = 0x0004;
const RIGHT: u16 = 0x0008;
const LB: u16 = 0x0100;
const RB: u16 = 0x0200;
const A: u16 = 0x1000;
const B: u16 = 0x2000;
const X: u16 = 0x4000;
const Y: u16 = 0x8000;
pub const TAKES: u16 = UP | DOWN | LEFT | RIGHT | LB | RB | A | B | X | Y;
pub const HINT: &str =
    "A type     X backspace     Y space     LB shift (twice = caps)     RB enter     B close";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ShiftState {
    Off,
    Once,
    Lock,
}

pub struct Keyboard {
    pub open: bool,
    pub rows: Vec<Vec<Key>>,
    pub sel: (usize, usize),
    pub shift: ShiftState,
    pub ctrl: bool,
    down: u16,
    armed: bool,
    repeat: Option<(u16, f32)>,
}

impl Keyboard {
    pub fn new() -> Keyboard {
        Keyboard {
            open: false,
            rows: layout(),
            sel: (2, 5),
            shift: ShiftState::Off,
            ctrl: false,
            down: 0,
            armed: false,
            repeat: None,
        }
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.shift = ShiftState::Off;
        self.ctrl = false;
        self.armed = false;
        self.repeat = None;
    }

    /// Handles the controller while open. Returns true if a redraw is needed.
    pub fn step(&mut self, p: &Pad, dt: f32, out: &mut Vec<Out>) -> bool {
        let now = p.buttons & TAKES;
        let new = now & !self.down;
        self.down = now;
        if !self.armed {
            // The button that opened the keyboard must be let go first.
            self.armed = now == 0;
            return false;
        }
        let mut changed = false;
        for bit in (0..16).map(|i| 1u16 << i).filter(|b| new & b != 0) {
            self.button(bit, out);
            changed = true;
            if self.repeats(bit) {
                self.repeat = Some((bit, 0.4));
            }
            if !self.open {
                return true;
            }
        }
        if let Some((bit, t)) = self.repeat {
            if now & bit == 0 {
                self.repeat = None;
            } else if t - dt <= 0.0 {
                self.button(bit, out);
                self.repeat = Some((bit, 0.07));
                changed = true;
            } else {
                self.repeat = Some((bit, t - dt));
            }
        }
        changed
    }

    fn repeats(&self, bit: u16) -> bool {
        match bit {
            UP | DOWN | LEFT | RIGHT | X => true,
            // Holding A repeats editing keys, but never doubles a letter.
            A => matches!(self.rows[self.sel.0][self.sel.1].kind, Kind::Vk(0x08 | 0x25..=0x28 | 0x2E)),
            _ => false,
        }
    }

    fn button(&mut self, bit: u16, out: &mut Vec<Out>) {
        match bit {
            UP => self.vertical(-1),
            DOWN => self.vertical(1),
            LEFT => self.horizontal(-1),
            RIGHT => self.horizontal(1),
            A => self.press(self.sel, out),
            B => self.fire(Kind::Close, out),
            X => self.fire(Kind::Vk(0x08), out),
            Y => self.fire(Kind::Char(' ', ' '), out),
            LB => self.fire(Kind::Shift, out),
            RB => self.fire(Kind::Vk(0x0D), out),
            _ => {}
        }
    }

    fn horizontal(&mut self, d: i32) {
        let n = self.rows[self.sel.0].len() as i32;
        self.sel.1 = (self.sel.1 as i32 + d).rem_euclid(n) as usize;
    }

    fn vertical(&mut self, d: i32) {
        let k = &self.rows[self.sel.0][self.sel.1];
        let mid = k.x * 2 + k.w;
        let r = (self.sel.0 as i32 + d).rem_euclid(self.rows.len() as i32) as usize;
        let c = self.rows[r]
            .iter()
            .position(|k| mid < (k.x + k.w) * 2)
            .unwrap_or(self.rows[r].len() - 1);
        self.sel = (r, c);
    }

    pub fn press(&mut self, at: (usize, usize), out: &mut Vec<Out>) {
        self.sel = at;
        self.fire(self.rows[at.0][at.1].kind, out);
    }

    fn fire(&mut self, kind: Kind, out: &mut Vec<Out>) {
        let shifted = self.shift != ShiftState::Off;
        match kind {
            Kind::Shift => {
                self.shift = match self.shift {
                    ShiftState::Off => ShiftState::Once,
                    ShiftState::Once => ShiftState::Lock,
                    ShiftState::Lock => ShiftState::Off,
                };
                return;
            }
            Kind::Ctrl => {
                self.ctrl = !self.ctrl;
                return;
            }
            Kind::Close => {
                self.set_open(false);
                return;
            }
            // Ctrl shortcuts need real key presses; plain text is sent as
            // characters, so it is right on every keyboard layout.
            Kind::Char(a, _) if self.ctrl && a.is_ascii_alphanumeric() => {
                self.tap(a.to_ascii_uppercase() as u16, shifted, out)
            }
            Kind::Char(a, b) => out.push(Out::Char(if shifted { b } else { a })),
            Kind::Vk(vk) => self.tap(vk, shifted, out),
        }
        self.ctrl = false;
        if self.shift == ShiftState::Once {
            self.shift = ShiftState::Off;
        }
    }

    fn tap(&self, vk: u16, shifted: bool, out: &mut Vec<Out>) {
        let mods: Vec<u16> = [(self.ctrl, 0x11), (shifted, 0x10)]
            .iter()
            .filter(|m| m.0)
            .map(|m| m.1)
            .collect();
        out.extend(mods.iter().map(|m| Out::Key(*m, true)));
        out.push(Out::Key(vk, true));
        out.push(Out::Key(vk, false));
        out.extend(mods.iter().rev().map(|m| Out::Key(*m, false)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kb() -> Keyboard {
        let mut k = Keyboard::new();
        k.set_open(true);
        k.step(&Pad::default(), 0.016, &mut vec![]);
        k
    }
    fn tap(k: &mut Keyboard, b: u16) -> Vec<Out> {
        let mut o = vec![];
        k.step(&Pad { buttons: b, ..Pad::default() }, 0.016, &mut o);
        k.step(&Pad::default(), 0.016, &mut o);
        o
    }

    #[test]
    fn rows_are_all_full_width() {
        for r in Keyboard::new().rows {
            let last = r.last().unwrap();
            assert_eq!(last.x + last.w, UNITS);
        }
    }

    #[test]
    fn types_moves_and_shifts() {
        let mut k = kb();
        assert_eq!(tap(&mut k, A), [Out::Char('g')]);
        tap(&mut k, RIGHT);
        assert_eq!(tap(&mut k, A), [Out::Char('h')]);
        tap(&mut k, LB);
        assert_eq!(tap(&mut k, A), [Out::Char('H')]);
        assert_eq!(tap(&mut k, A), [Out::Char('h')]);
        tap(&mut k, LB);
        tap(&mut k, LB);
        assert_eq!(tap(&mut k, A), [Out::Char('H')]);
        assert_eq!(tap(&mut k, A), [Out::Char('H')]);
        assert_eq!(tap(&mut k, Y), [Out::Char(' ')]);
    }

    #[test]
    fn every_key_is_reachable_by_dpad() {
        let mut seen = std::collections::HashSet::new();
        let mut todo = vec![(2, 5)];
        while let Some(s) = todo.pop() {
            if seen.insert(s) {
                for d in [UP, DOWN, LEFT, RIGHT] {
                    let mut k = kb();
                    k.sel = s;
                    tap(&mut k, d);
                    todo.push(k.sel);
                }
            }
        }
        assert_eq!(seen.len(), Keyboard::new().rows.iter().map(Vec::len).sum::<usize>());
    }

    #[test]
    fn opening_button_is_ignored_until_released_and_b_closes() {
        let mut k = Keyboard::new();
        k.set_open(true);
        let mut o = vec![];
        for _ in 0..100 {
            k.step(&Pad { buttons: X, ..Pad::default() }, 0.016, &mut o);
        }
        assert_eq!(o, []);
        k.step(&Pad::default(), 0.016, &mut o);
        assert_eq!(tap(&mut k, X), [Out::Key(8, true), Out::Key(8, false)]);
        assert_eq!(tap(&mut k, B), []);
        assert!(!k.open);
    }

    #[test]
    fn ctrl_c_is_a_real_shortcut() {
        let mut k = kb();
        let mut o = vec![];
        k.press((4, 0), &mut o);
        k.press((3, 3), &mut o);
        assert_eq!(o, [Out::Key(0x11, true), Out::Key(0x43, true), Out::Key(0x43, false), Out::Key(0x11, false)]);
        assert!(!k.ctrl);
    }
}
