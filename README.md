<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/wordmark-dark.png">
    <img src="docs/assets/wordmark-light.png" width="360" alt="PinIt — pin any window always on top">
  </picture>
</p>

<p align="center">
  <b>Keep any window always on top on Windows 11 & 10 — instantly, with a global hotkey.</b>
</p>

<p align="center">
  <a href="https://github.com/Razee4315/Pin-It/releases/latest"><img src="https://img.shields.io/github/v/release/Razee4315/Pin-It?style=flat-square" alt="Latest release"></a>
  <a href="https://github.com/Razee4315/Pin-It/releases"><img src="https://img.shields.io/github/downloads/Razee4315/Pin-It/total?style=flat-square" alt="Downloads"></a>
  <a href="https://github.com/Razee4315/Pin-It/releases/latest"><img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?style=flat-square" alt="Platform"></a>
  <a href="https://slint.dev"><img src="https://img.shields.io/badge/built%20with-Rust%20%26%20Slint-DEA584?style=flat-square" alt="Built with Rust and Slint"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-green?style=flat-square" alt="License: Apache 2.0"></a>
</p>

Press `Win+Ctrl+T` and the focused window stays on top of everything else. Slide its opacity down to see through it. Let PinIt start with Windows and your pins come back after a restart. A single-purpose alternative to installing a whole utility suite, written in Rust with a [Slint](https://slint.dev) interface and talking directly to the Windows API.

<p align="center">
  <img src="docs/assets/pin-it-demo.gif" width="720" alt="PinIt in action: pinning a Notepad window always on top with Win+Ctrl+T, then fading its opacity to see through it">
  <br>
  <em>Pin a window, fade it, and keep working — all from one hotkey</em>
</p>

## Download

**[⬇ Download the latest release](https://github.com/Razee4315/Pin-It/releases/latest)** — Windows 10 & 11, free.

| File | What it is |
|------|------------|
| `PinIt_x.y.z_x64-setup.exe` | Installer (recommended) — Start Menu shortcut + uninstaller |
| `PinIt-portable-x64.zip` | Portable — unzip and run, no installation |

> **Note:** The installers are not yet code-signed, so Windows SmartScreen may show "Windows protected your PC". Click **More info → Run anyway**. PinIt is fully open source (Apache 2.0) — audit the code or build it yourself from this repository.

## Features

- **Global hotkey pinning** — `Win+Ctrl+T` pins/unpins the focused window and says so right on it. No clicking through menus.
- **See what's pinned** — a thin border marks every pinned window for as long as it is pinned. Prefer without? Switch it off in Settings.
- **Per-window transparency** — make any pinned window see-through with `Win+Ctrl+=` / `Win+Ctrl+-` or a slider. Great for reference docs, video calls, or notes over your work.
- **Pins survive restarts** — PinIt remembers what you pinned (and its opacity). Let it start with Windows (it asks with your first pin) and it pins each window again as soon as that window is open.
- **Windows 11 topmost re-enforcement** — Win11's compositor sometimes strips the always-on-top flag; PinIt re-applies it automatically.
- **Your keys** — click a shortcut and press the keys you want. PinIt tells you when another app already has them.
- **Undo** — unpinned the wrong window, or all of them? One click brings them back as they were.
- **Click-through** — let mouse clicks pass through a faded window to whatever is behind it.
- **System tray app** — closes to the tray and stays out of your way; the tray menu lists your pinned windows. Optional start-with-Windows.
- **Light and dark** — follows your Windows colour mode.
- **Speaks your language**: English, 简体中文, Español, Français, Português (Brasil), Русский, हिन्दी, বাংলা, العربية and اردو, picked from your Windows display language. Arabic and Urdu are laid out right to left.
- **Tiny and fast** — a single 9.5 MB exe in Rust, talking directly to the Windows API. About 6 MB of private memory, instant response.

## Keyboard Shortcuts

| Action | Default shortcut |
|--------|------------------|
| Pin / unpin focused window | `Win` + `Ctrl` + `T` |
| Increase opacity | `Win` + `Ctrl` + `=` |
| Decrease opacity | `Win` + `Ctrl` + `-` |
| Show / hide PinIt | `Win` + `Ctrl` + `P` |

## How PinIt compares

All three are free and pin a window with a shortcut. This is where they differ:

| Feature | **PinIt** | PowerToys <sub>Always On Top module</sub> | DeskPins <sub>classic freeware</sub> |
|---|:---:|:---:|:---:|
| What you install | One small app that only pins | A suite of many utilities | One small app that only pins |
| Brings your pinned windows back after a restart | ✅ **Yes, with their opacity** ¹ | Not documented | Automatic pinning by wildcard rules you write |
| Fade a pinned window | ✅ 20 to 100%, keys or slider | ✅ Keys, since 0.98 ² | Not documented |
| Let clicks go through a pinned window | ✅ **Yes** | Not documented | Not documented |
| Latest version | Actively maintained | Actively maintained | 1.32, from 2015 |

> **The short version:** PowerToys is great when you want its other utilities too. PinIt is for when you only want pinning, and want your windows, their opacity and click-through to come back after a restart.

¹ With "Start PinIt with Windows" on, which PinIt offers with your first pin.<br>
² [PowerToys 0.98 release notes](https://github.com/microsoft/PowerToys/releases/tag/v0.98.0). "Not documented" means the tool's own pages don't mention it ([PowerToys](https://learn.microsoft.com/en-us/windows/powertoys/always-on-top), [DeskPins](https://efotinis.neocities.org/deskpins/)), checked in December 2026. PowerToys uses `Win+Ctrl+T` for pinning too; if both run, PinIt tells you and lets you pick other keys.

## FAQ

### How do I keep a window always on top in Windows 11?

Windows has no built-in always-on-top button. Install PinIt, click the window you want to keep visible, and press `Win+Ctrl+T` — it stays on top of every other window until you unpin it.

### What is the keyboard shortcut to pin a window on top?

PinIt's default is `Win+Ctrl+T` to toggle pinning.

### Can I make a window transparent / see-through on Windows?

Yes — pin a window with PinIt, then press `Win+Ctrl+-` to fade it (down to 20% opacity) or `Win+Ctrl+=` to make it solid again. Each pinned window keeps its own opacity level.

### Do my pinned windows stay on top after I restart?

Yes, if PinIt starts with Windows: it offers that with your first pin, and the switch is in Settings. PinIt saves your pins (app, window title and opacity) to `%LOCALAPPDATA%\PinIt`. After a restart, each saved window is pinned again as soon as it is open with the same title (marks like the `*` for unsaved changes don't matter). Windows that aren't open yet are listed as "Waiting" in PinIt. If a title has changed, or several windows have the same one, PinIt doesn't guess: use the magnifier on that row to choose the window yourself. Quitting PinIt yourself (tray → Quit) unpins everything and clears the list.

### Does it work with apps running as administrator?

Windows security (UIPI) prevents normal apps from modifying elevated windows. To pin a window that's running as administrator, run PinIt as administrator too.

### Is PinIt free and open source?

Yes — PinIt is completely free and open source under the [Apache 2.0 license](LICENSE). Use it, modify it, and redistribute it, including commercially.

## Building from source

### Prerequisites

- [Rust](https://rustup.rs/) 1.88 or newer with the MSVC toolchain (the default on Windows)

### Build

```bash
# Clone the repository
git clone https://github.com/Razee4315/Pin-It.git
cd Pin-It

# Test and build
cd rust
cargo test
cargo build --release
```

The executable is `rust/target/release/pinit.exe`; it needs no other files. To produce the installer, copy it to `dist/PinIt/PinIt.exe` and run the [Inno Setup](https://jrsoftware.org/isinfo.php) script at `installer/PinIt.iss` (the exact steps are in `.github/workflows/build.yml`). More detail is in [`rust/README.md`](rust/README.md).

> Every push is built automatically by GitHub Actions (`.github/workflows/build.yml`), which produces the installer and a portable ZIP. Pushing a `v*` tag publishes them to a GitHub Release.

## Why PinIt?

As a developer moving between Linux and Windows, I always missed the native ability to keep any window on top. While Linux desktop environments often have this built-in, Windows options were limited.

The most common solution, Microsoft PowerToys, comes bundled with dozens of other utilities I didn't need. I wanted a lightweight, singular-purpose tool that does one thing and does it well — without the bloat. PinIt was born from the desire for a clean, simple, and resource-efficient alternative that feels like a native part of the system.

## Tech Stack

- **Language**: Rust
- **UI**: [Slint](https://slint.dev) (software renderer), direct Windows API through the `windows` crate
- **Build**: Cargo + Inno Setup

> Versions 2.x were C++ with Qt 6; those sources stay in `src/` and `tests/` for reference. The first version (1.x) was Rust + Tauri and is preserved on the [`legacy-tauri`](https://github.com/Razee4315/Pin-It/tree/legacy-tauri) branch.

## License

PinIt is open source under the **[Apache License 2.0](LICENSE)** — free to use, modify, and redistribute, including for commercial purposes.

## Author

**Saqlain Abbas**
Email: saqlainrazee@gmail.com

GitHub: [@Razee4315](https://github.com/Razee4315)
