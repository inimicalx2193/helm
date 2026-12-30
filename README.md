# Helm

Control your Windows PC with an Xbox controller. Helm turns the controller into a mouse and keyboard on the desktop, and gets out of the way when you start a game.

- **Pauses itself for games.** While a fullscreen or borderless game is in front, Helm stops reading the controller and sends nothing, so the game sees a normal Xbox controller.
- **Built-in on-screen keyboard** made for a controller. It works with the D-pad, or by pointing and clicking.
- **Small.** One native program of a few hundred KB, using about 2.5 MB of private memory. It has no dependencies.
- **Remappable** through a plain text file. Changes apply within a few seconds.

Helm is new and has been tested on one Windows 11 PC with one Xbox Wireless Controller over Bluetooth. Bug reports are welcome.

## Build and run

You need [Rust](https://rustup.rs).

```powershell
cargo build --release
```

Copy `Helm.exe` from inside `target\release` to a folder of its own and run it. It appears as a gamepad icon in the system tray, and creates its settings file, `Helm.ini`, next to itself.

## Controls

| Controller | Action |
|---|---|
| Right stick / left stick | Move pointer / scroll |
| RT / LT | Left / right click |
| A / B | Enter / Esc |
| X | On-screen keyboard |
| Y | Start menu |
| LB / RB | Back / forward |
| D-pad | Arrow keys |
| View / Menu | Show desktop / Task View |
| Press left / right stick | Voice typing / middle click |
| Hold View + Menu for half a second | Turn Helm off or on |

While the on-screen keyboard is open:

| Controller | Action |
|---|---|
| D-pad | Move between keys |
| A | Type the highlighted key |
| X | Backspace |
| Y | Space |
| LB | Shift (twice for caps lock) |
| RB | Enter |
| B | Close |

## Tray icon

| Color | Meaning |
|---|---|
| Green | Controlling the PC |
| Orange | Paused for a game |
| Red | Turned off |
| Gray | No controller found |

Its menu can also set Helm to always or never pause for the last program you used, which is useful for games in a window and for fullscreen video players.

## Known limits

- Helm can't control programs running as administrator unless it runs as administrator too. It never works on UAC prompts or the sign-in screen.
- Some parts of Windows, such as Start and Settings, respond to controllers themselves, so a press there may count twice.
- If you Alt+Tab out of a game, Helm resumes. Some games keep reading the controller in the background.

## Tests

```powershell
cargo test
```

One test nudges the real mouse pointer and puts it back, so it can fail if the mouse is moving at that moment.

## License

[MIT](LICENSE)
