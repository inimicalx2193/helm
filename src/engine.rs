//! Turns controller state into mouse and keyboard events. No Windows calls,
//! so all of it can be tested without a controller.

use crate::config::{Action, Config, MouseBtn, MENU, VIEW};

#[derive(Clone, Copy, Default, Debug)]
pub struct Pad {
    /// XInput button bits
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Move(i32, i32),
    Wheel(i32),
    HWheel(i32),
    Button(MouseBtn, bool),
    Key(u16, bool),
    Run(String),
    Toggle,
    Char(char),
    Keyboard,
}

/// XInput bit for each of the first 14 entries of config::BUTTONS.
const XBITS: [u16; 14] = [
    0x1000, 0x2000, 0x4000, 0x8000, 0x0100, 0x0200, 0x0020, 0x0010, 0x0040, 0x0080, 0x0001, 0x0002,
    0x0004, 0x0008,
];
const CHORD_SECS: f32 = 0.5;
const REPEAT_DELAY: f32 = 0.4;
const REPEAT_EVERY: f32 = 0.05;
const WHEEL_STEP: f32 = 40.0;
const GEARS: [f32; 3] = [1.0, 0.4, 1.8];

#[derive(Default)]
pub struct Engine {
    down: u16,
    held: [Option<Action>; 16],
    /// False until every button is released, so a button still held from a
    /// game (or from before a toggle) never fires on the desktop.
    armed: bool,
    chord_time: f32,
    chord_seen: bool,
    repeat: Option<(usize, f32)>,
    mouse: (f32, f32),
    wheel: (f32, f32),
    gear: usize,
}

impl Engine {
    /// Returns true while the controller is in use (caller polls faster).
    pub fn step(&mut self, c: &Config, p: &Pad, dt: f32, enabled: bool, out: &mut Vec<Out>) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        let prev = self.down;
        let now = self.mask(p);
        self.down = now;

        let chord = 1u16 << VIEW | 1 << MENU;
        if now & chord == chord {
            self.chord_seen = true;
            let before = self.chord_time;
            self.chord_time += dt;
            if before < CHORD_SECS && self.chord_time >= CHORD_SECS {
                self.release_all(out);
                out.push(Out::Toggle);
                return true;
            }
        } else {
            self.chord_time = 0.0;
        }

        if !enabled {
            self.release_all(out);
            if now & chord == 0 {
                self.chord_seen = false;
            }
            return now != 0;
        }

        let (l, r) = (
            stick(p.lx, p.ly, c.deadzone, c.curve),
            stick(p.rx, p.ry, c.deadzone, c.curve),
        );
        if !self.armed {
            if now & chord == 0 {
                self.chord_seen = false;
            }
            self.armed = now == 0;
            return true;
        }

        for i in 0..16 {
            let bit = 1u16 << i;
            let (was, is) = (prev & bit != 0, now & bit != 0);
            if i == VIEW || i == MENU {
                // These act on release, so holding both can mean "toggle".
                if was && !is && !self.chord_seen {
                    self.press(i, c, out);
                    self.release(i, out);
                }
            } else if is && !was {
                self.press(i, c, out);
            } else if was && !is {
                self.release(i, out);
            }
        }
        if now & chord == 0 {
            self.chord_seen = false;
        }

        if let Some((i, mut t)) = self.repeat {
            t -= dt;
            if t <= 0.0 {
                if let Some(Action::Keys { key, .. }) = &self.held[i] {
                    out.push(Out::Key(*key, true));
                }
                t += REPEAT_EVERY;
            }
            self.repeat = Some((i, t));
        }

        let (m, s) = if c.mouse_right_stick { (r, l) } else { (l, r) };
        if m == (0.0, 0.0) {
            self.mouse = (0.0, 0.0);
        } else {
            let speed = c.speed * GEARS[self.gear];
            self.mouse.0 += m.0 * speed * dt;
            self.mouse.1 -= m.1 * speed * dt;
            let d = (self.mouse.0.trunc(), self.mouse.1.trunc());
            self.mouse.0 -= d.0;
            self.mouse.1 -= d.1;
            if d != (0.0, 0.0) {
                out.push(Out::Move(d.0 as i32, d.1 as i32));
            }
        }
        if s == (0.0, 0.0) {
            self.wheel = (0.0, 0.0);
        } else {
            self.wheel.0 += s.0 * c.scroll * 120.0 * dt;
            self.wheel.1 += s.1 * c.scroll * 120.0 * dt;
            let h = (self.wheel.0 / WHEEL_STEP).trunc() * WHEEL_STEP;
            let v = (self.wheel.1 / WHEEL_STEP).trunc() * WHEEL_STEP;
            self.wheel.0 -= h;
            self.wheel.1 -= v;
            if v != 0.0 {
                out.push(Out::Wheel(v as i32));
            }
            if h != 0.0 {
                out.push(Out::HWheel(h as i32));
            }
        }
        now != 0 || m != (0.0, 0.0) || s != (0.0, 0.0)
    }

    /// Lets go of everything and waits for a neutral controller.
    pub fn release_all(&mut self, out: &mut Vec<Out>) {
        for i in 0..16 {
            self.release(i, out);
        }
        self.armed = false;
        self.mouse = (0.0, 0.0);
        self.wheel = (0.0, 0.0);
    }

    fn mask(&self, p: &Pad) -> u16 {
        let mut m = 0;
        for (i, b) in XBITS.iter().enumerate() {
            if p.buttons & b != 0 {
                m |= 1 << i;
            }
        }
        for (i, v) in [(14, p.lt), (15, p.rt)] {
            // Separate press and release points, so a trigger cannot flutter.
            let limit = if self.down & (1 << i) != 0 { 40 } else { 80 };
            if v > limit {
                m |= 1 << i;
            }
        }
        m
    }

    fn press(&mut self, i: usize, c: &Config, out: &mut Vec<Out>) {
        let a = c.actions[i].clone();
        match &a {
            Action::None => return,
            Action::Keyboard => {
                out.push(Out::Keyboard);
                return;
            }
            Action::Speed => {
                self.gear = (self.gear + 1) % GEARS.len();
                return;
            }
            Action::Mouse(b) => out.push(Out::Button(*b, true)),
            Action::Run(cmd) => {
                out.push(Out::Run(cmd.clone()));
                return;
            }
            Action::Keys { mods, key } => {
                // Combos and the Windows key are tapped, never left held.
                if !mods.is_empty() || *key == 0x5B {
                    out.extend(mods.iter().map(|m| Out::Key(*m, true)));
                    out.push(Out::Key(*key, true));
                    out.push(Out::Key(*key, false));
                    out.extend(mods.iter().rev().map(|m| Out::Key(*m, false)));
                    return;
                }
                out.push(Out::Key(*key, true));
                if matches!(*key, 0x08 | 0x21 | 0x22 | 0x25..=0x28 | 0x2E | 0xAE | 0xAF) {
                    self.repeat = Some((i, REPEAT_DELAY));
                }
            }
        }
        self.held[i] = Some(a);
    }

    fn release(&mut self, i: usize, out: &mut Vec<Out>) {
        if self.repeat.is_some_and(|(r, _)| r == i) {
            self.repeat = None;
        }
        match self.held[i].take() {
            Some(Action::Mouse(b)) => out.push(Out::Button(b, false)),
            Some(Action::Keys { key, .. }) => out.push(Out::Key(key, false)),
            _ => {}
        }
    }
}

/// Round deadzone plus response curve. Output length is 0..=1.
fn stick(x: i16, y: i16, dz: f32, curve: f32) -> (f32, f32) {
    let (x, y) = (x as f32 / 32767.0, y as f32 / 32767.0);
    let len = x.hypot(y);
    if len <= dz {
        return (0.0, 0.0);
    }
    let k = ((len.min(1.0) - dz) / (1.0 - dz)).powf(curve) / len;
    (x * k, y * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.008;
    const A: u16 = 0x1000;
    const VIEWB: u16 = 0x20;
    const MENUB: u16 = 0x10;

    struct T {
        e: Engine,
        c: Config,
    }
    impl T {
        fn new() -> T {
            let mut t = T { e: Engine::default(), c: Config::parse("") };
            t.go(Pad::default(), 1, true);
            t
        }
        fn go(&mut self, p: Pad, n: usize, on: bool) -> Vec<Out> {
            let mut o = vec![];
            for _ in 0..n {
                self.e.step(&self.c, &p, DT, on, &mut o);
            }
            o
        }
    }
    fn btn(b: u16) -> Pad {
        Pad { buttons: b, ..Pad::default() }
    }

    #[test]
    fn trigger_clicks_and_drags() {
        let mut t = T::new();
        let rt = |v| Pad { rt: v, ..Pad::default() };
        assert_eq!(t.go(rt(255), 50, true), [Out::Button(MouseBtn::Left, true)]);
        assert_eq!(t.go(rt(60), 5, true), []); // hysteresis
        assert_eq!(t.go(rt(0), 5, true), [Out::Button(MouseBtn::Left, false)]);
    }

    #[test]
    fn full_tilt_moves_at_configured_speed_and_drift_is_ignored() {
        let mut t = T::new();
        let p = Pad { rx: 32767, ..Pad::default() };
        let sum: i32 = t.go(p, 125, true).iter().map(|o| match o {
            Out::Move(x, 0) => *x,
            o => panic!("{o:?}"),
        }).sum();
        assert!((sum - 1500).abs() <= 2, "{sum}");
        assert_eq!(t.go(Pad { rx: 5000, ry: -2000, ..Pad::default() }, 200, true), []);
    }

    #[test]
    fn speed_button_cycles() {
        let mut t = T::new();
        t.c = Config::parse("a = speed");
        let mut seen = vec![];
        for _ in 0..4 {
            let o = t.go(Pad { rx: 32767, ..Pad::default() }, 125, true);
            seen.push(o.iter().map(|o| if let Out::Move(x, _) = o { *x } else { 0 }).sum::<i32>());
            t.go(btn(A), 2, true);
            t.go(Pad::default(), 1, true);
        }
        for (s, want) in seen.iter().zip([1500, 600, 2700, 1500]) {
            assert!((s - want).abs() <= 3, "{seen:?}");
        }
    }

    #[test]
    fn up_is_up() {
        let mut t = T::new();
        assert!(matches!(t.go(Pad { ry: 32767, ..Pad::default() }, 1, true)[0], Out::Move(0, y) if y < 0));
        assert!(matches!(t.go(Pad { ly: 32767, ..Pad::default() }, 9, true)[0], Out::Wheel(w) if w > 0));
    }

    #[test]
    fn pausing_releases_held_buttons_and_sends_nothing_in_game() {
        let mut t = T::new();
        t.go(Pad { rt: 255, ..btn(A) }, 3, true);
        let mut o = vec![];
        t.e.release_all(&mut o);
        assert_eq!(o, [Out::Key(0x0D, false), Out::Button(MouseBtn::Left, false)]);
        // Still held on return: nothing until released, then works again.
        assert_eq!(t.go(Pad { rt: 255, ..btn(A) }, 50, true), []);
        assert_eq!(t.go(Pad::default(), 2, true), []);
        assert_eq!(t.go(btn(A), 1, true), [Out::Key(0x0D, true)]);
    }

    #[test]
    fn chord_toggles_once_without_firing_view_or_menu() {
        let mut t = T::new();
        t.go(btn(VIEWB), 3, true);
        assert_eq!(t.go(btn(VIEWB | MENUB), 200, true), [Out::Toggle]);
        assert_eq!(t.go(btn(MENUB), 3, false), []);
        assert_eq!(t.go(Pad::default(), 3, false), []);
        assert_eq!(t.go(btn(A), 20, false), []);
        t.go(Pad::default(), 1, false);
        assert_eq!(t.go(btn(VIEWB | MENUB), 200, false), [Out::Toggle]);
        assert_eq!(t.go(btn(VIEWB), 3, true), []);
        assert_eq!(t.go(Pad::default(), 3, true), []);
        // View alone fires on release, as a complete tap.
        assert_eq!(t.go(btn(VIEWB), 3, true), []);
        assert_eq!(t.go(Pad::default(), 3, true), [
            Out::Key(0x5B, true), Out::Key(0x44, true), Out::Key(0x44, false), Out::Key(0x5B, false),
        ]);
    }

    #[test]
    fn arrows_repeat_enter_does_not() {
        let mut t = T::new();
        let n = t.go(btn(0x0002), 125, true).len(); // one second
        assert!((12..=14).contains(&n), "{n}");
        t.go(Pad::default(), 1, true);
        assert_eq!(t.go(btn(A), 125, true).len(), 1);
    }
}
