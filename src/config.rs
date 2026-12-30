//! Settings file parsing. Bad lines are reported and fall back to the default.

pub const DEFAULT_INI: &str = include_str!("default.ini");

/// Order matters: index = bit in the engine's button mask.
pub const BUTTONS: [&str; 16] = [
    "a", "b", "x", "y", "lb", "rb", "view", "menu", "ls", "rs", "up", "down", "left", "right",
    "lt", "rt",
];
pub const VIEW: usize = 6;
pub const MENU: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MouseBtn {
    Left,
    Right,
    Middle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    None,
    Mouse(MouseBtn),
    Keys { mods: Vec<u16>, key: u16 },
    Run(String),
    /// Steps the pointer through normal, slow and fast
    Speed,
    /// Shows or hides the on-screen keyboard
    Keyboard,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub games: Vec<String>,
    pub not_games: Vec<String>,
    pub mouse_right_stick: bool,
    pub speed: f32,
    pub curve: f32,
    pub scroll: f32,
    pub deadzone: f32,
    pub actions: Vec<Action>,
    pub errors: Vec<String>,
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config {
            games: vec![],
            not_games: vec![],
            mouse_right_stick: true,
            speed: 1500.0,
            curve: 2.0,
            scroll: 14.0,
            deadzone: 0.18,
            actions: vec![Action::None; BUTTONS.len()],
            errors: vec![],
        };
        // Defaults first, so a missing or bad line keeps its default.
        c.apply(DEFAULT_INI);
        c.errors.clear();
        c.apply(text);
        c
    }

    fn apply(&mut self, text: &str) {
        for (n, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            let ok = match line.split_once('=') {
                Some((k, v)) => self.set(&k.trim().to_ascii_lowercase(), v.trim()),
                None => false,
            };
            if !ok {
                self.errors.push(format!("line {}: {}", n + 1, line));
            }
        }
    }

    fn set(&mut self, key: &str, v: &str) -> bool {
        fn num(v: &str, lo: f32, hi: f32, to: &mut f32) -> bool {
            match v.parse::<f32>() {
                Ok(x) if x >= lo && x <= hi => {
                    *to = x;
                    true
                }
                _ => false,
            }
        }
        match key {
            "games" => self.games = list(v),
            "not_games" => self.not_games = list(v),
            "mouse_stick" => match v.to_ascii_lowercase().as_str() {
                "right" => self.mouse_right_stick = true,
                "left" => self.mouse_right_stick = false,
                _ => return false,
            },
            "mouse_speed" => return num(v, 50.0, 20000.0, &mut self.speed),
            "mouse_curve" => return num(v, 1.0, 5.0, &mut self.curve),
            "scroll_speed" => return num(v, 1.0, 200.0, &mut self.scroll),
            "deadzone" => return num(v, 0.05, 0.5, &mut self.deadzone),
            _ => {
                let Some(i) = BUTTONS.iter().position(|b| *b == key) else {
                    return false;
                };
                match parse_action(v) {
                    Some(a) => self.actions[i] = a,
                    None => return false,
                }
            }
        }
        true
    }
}

fn list(v: &str) -> Vec<String> {
    v.split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn parse_action(v: &str) -> Option<Action> {
    if v.len() > 4 && v.is_char_boundary(4) && v[..4].eq_ignore_ascii_case("run:") {
        return Some(Action::Run(v[4..].trim().trim_matches('"').to_string()));
    }
    let v = v.to_ascii_lowercase();
    match v.as_str() {
        "none" | "" => return Some(Action::None),
        "keyboard" => return Some(Action::Keyboard),
        "speed" => return Some(Action::Speed),
        "left_click" => return Some(Action::Mouse(MouseBtn::Left)),
        "right_click" => return Some(Action::Mouse(MouseBtn::Right)),
        "middle_click" => return Some(Action::Mouse(MouseBtn::Middle)),
        _ => {}
    }
    let mut codes = vec![];
    for part in v.split('+') {
        codes.push(vk(part.trim())?);
    }
    let key = codes.pop()?;
    // Everything before the last key must be a modifier.
    if codes.iter().any(|c| !matches!(c, 0x10 | 0x11 | 0x12 | 0x5B)) {
        return None;
    }
    Some(Action::Keys { mods: codes, key })
}

fn vk(name: &str) -> Option<u16> {
    let b = name.as_bytes();
    if b.len() == 1 && b[0].is_ascii_alphanumeric() {
        return Some(b[0].to_ascii_uppercase() as u16);
    }
    if let Some(n) = name.strip_prefix('f').and_then(|s| s.parse::<u16>().ok()) {
        return (1..=24).contains(&n).then_some(0x6F + n);
    }
    Some(match name {
        "shift" => 0x10,
        "ctrl" => 0x11,
        "alt" => 0x12,
        "win" => 0x5B,
        "enter" => 0x0D,
        "esc" | "escape" => 0x1B,
        "tab" => 0x09,
        "space" => 0x20,
        "backspace" => 0x08,
        "delete" => 0x2E,
        "insert" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "apps" => 0x5D,
        "printscreen" => 0x2C,
        "browser_back" => 0xA6,
        "browser_forward" => 0xA7,
        "mute" => 0xAD,
        "volume_down" => 0xAE,
        "volume_up" => 0xAF,
        "next_track" => 0xB0,
        "prev_track" => 0xB1,
        "play_pause" => 0xB3,
        _ => return None,
    })
}

/// Rewrites one `key = a, b` line in the file text, keeping everything else.
pub fn with_list(text: &str, key: &str, items: &[String]) -> String {
    let new = format!("{} = {}", key, items.join(", "));
    let mut done = false;
    let mut out: Vec<String> = vec![];
    for l in text.lines() {
        let is_key = l
            .split_once('=')
            .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key));
        if is_key {
            // Duplicates are dropped: the last one would otherwise win.
            if !done {
                out.push(new.clone());
                done = true;
            }
        } else {
            out.push(l.to_string());
        }
    }
    if !done {
        out.push(new);
    }
    out.join("\r\n") + "\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_is_valid() {
        let mut c = Config::parse("");
        c.errors.clear();
        c.apply(DEFAULT_INI);
        assert_eq!(c.errors, Vec::<String>::new());
        assert_eq!(c.actions[15], Action::Mouse(MouseBtn::Left));
        assert_eq!(c.actions[4], Action::Keys { mods: vec![0x12], key: 0x25 });
        assert!(c.not_games.contains(&"chrome.exe".to_string()));
    }

    #[test]
    fn bad_lines_keep_defaults_and_are_reported() {
        let c = Config::parse("a = banana\nmouse_speed = NaN\nfoo = 1\nb = a+left\ndeadzone = 9");
        assert_eq!(c.errors.len(), 5);
        assert_eq!(c.actions[0], Action::Keys { mods: vec![], key: 0x0D });
        assert_eq!(c.speed, 1500.0);
    }

    #[test]
    fn list_edit_round_trips() {
        let t = with_list(DEFAULT_INI, "games", &["foo.exe".into(), "bar.exe".into()]);
        let c = Config::parse(&t);
        assert_eq!(c.games, ["foo.exe", "bar.exe"]);
        assert!(c.errors.is_empty());
        assert!(c.not_games.contains(&"vlc.exe".to_string()));
        assert_eq!(t.lines().count(), DEFAULT_INI.lines().count());
    }

    #[test]
    fn run_action() {
        assert_eq!(
            parse_action("run:\"C:\\A b\\c.exe\""),
            Some(Action::Run("C:\\A b\\c.exe".into()))
        );
    }
}
