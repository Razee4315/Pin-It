<p align="center">
  <a href="https://razee4315.github.io/Pin-It/"><strong>Live website</strong></a>
  &nbsp; · &nbsp;
  <a href="https://github.com/Razee4315/Pin-It/releases/latest/download/PinIt-setup-x64.exe">Windows installer</a>
  &nbsp; · &nbsp;
  <a href="https://github.com/Razee4315/Pin-It/releases/latest/download/PinIt-portable-x64.zip">Portable ZIP</a>
</p>

<p align="center">
  <a href="https://razee4315.github.io/Pin-It/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/readme/meadow-dark.webp">
      <img src=".github/readme/meadow-light.webp" width="100%" alt="PinIt — Keep any window always on top with Win + Ctrl + T on Windows 10 and 11.">
    </picture>
  </a>
</p>

**PinIt** keeps any window on top while you work in another app. Watch a tutorial above your editor, or pin a reference photo over your canvas, fade it, and draw right through it.

[Try the interactive demo](https://razee4315.github.io/Pin-It/#demo) in your browser. Turn on **Click through** and check off an item behind the camper photo.

## Pin your first window

1. [Install PinIt](https://github.com/Razee4315/Pin-It/releases/latest/download/PinIt-setup-x64.exe) on Windows 10 or 11 (x64), or unzip the [portable version](https://github.com/Razee4315/Pin-It/releases/latest/download/PinIt-portable-x64.zip) and run `PinIt.exe`.
2. Open PinIt and select the window you want to keep visible.
3. Press <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>T</kbd>. A thin border marks the pinned window. Press the same keys to unpin it.

Prefer a mouse? Choose **Pin a window…** from the tray menu and search by title. If you unpin the wrong window, select **Undo**.

## Keyboard shortcuts

| Action | Default shortcut |
| --- | --- |
| Pin or unpin the active window | <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>T</kbd> |
| Decrease opacity | <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>-</kbd> |
| Increase opacity | <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>=</kbd> |
| Show or hide PinIt | <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>P</kbd> |

To change a shortcut, click it in PinIt and press the new keys. PinIt tells you if another app already uses them.

## Working with pinned windows

- **Adjust opacity.** Each window has its own slider, from 20% to 100%. Keep a call fully visible while you fade your notes.
- **Click through a window.** Use the pointer button beside a slider to send clicks to the app underneath. Toggle it again to interact with the pinned window.
- **Restore pins on restart.** Turn on **Start PinIt with Windows**. When you reopen a matching window, PinIt restores its pin, opacity and click-through setting.

<details>
<summary>See the PinIt controls</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/site/app-dark.webp">
    <img src="docs/site/app.webp" width="420" alt="PinIt showing a video at 50% opacity and Notes at 100%, with a separate click-through button for each.">
  </picture>
</p>

You can turn off the border in **Settings**. Closing the panel leaves PinIt running in the system tray. Choosing **Quit** from the tray clears both active and waiting pins.

</details>

## Common questions

<details>
<summary>Why does Windows show a warning?</summary>

The installer is not yet code-signed, so Windows SmartScreen may show “Windows protected your PC.” The [latest release](https://github.com/Razee4315/Pin-It/releases/latest) includes [SHA-256 checksums](https://github.com/Razee4315/Pin-It/releases/latest/download/SHA256SUMS.txt) for checking your download.

</details>

<details>
<summary>Why is a pin listed as waiting?</summary>

PinIt matches the app and window title. If the title changed or several windows match, use the magnifying glass beside the waiting pin to choose the right one. PinIt stores your settings and pins in `%LOCALAPPDATA%\PinIt\pinned.json`.

</details>

<details>
<summary>Can I pin a window running as administrator?</summary>

PinIt needs the same privileges as the window you want to pin. Some apps also manage their own transparency.

</details>

<details>
<summary>How does PinIt work alongside PowerToys?</summary>

Both use <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>T</kbd> by default. If you run both, change the shortcut in one of them.

[Compare PinIt, PowerToys and DeskPins](https://razee4315.github.io/Pin-It/pinit-vs-powertoys/) or [explore five ways to keep a window on top](https://razee4315.github.io/Pin-It/always-on-top-windows-11/).

</details>

<details>
<summary>Which languages and themes are available?</summary>

PinIt follows your Windows light or dark theme and display language. You can also choose a language in **Settings**.

English · 简体中文 · Español · Français · Português (Brasil) · Русский · हिन्दी · বাংলা · العربية · اردو

Arabic and Urdu use a right-to-left layout.

</details>

## Build from source

PinIt uses Rust, [Slint](https://slint.dev/) and the Windows API. On Windows, install [Rust](https://rustup.rs/) 1.88 or newer with the MSVC toolchain, then run these commands.

```powershell
git clone https://github.com/Razee4315/Pin-It.git
Set-Location Pin-It/rust
cargo test --locked
cargo build --release --locked
```

The standalone executable is `rust/target/release/pinit.exe`. See the [Rust project guide](rust/README.md) for the code layout and the [build workflow](.github/workflows/build.yml) for packaging with [Inno Setup](installer/PinIt.iss).

<details>
<summary>Why I built PinIt</summary>

When I moved between Linux and Windows, I missed being able to keep a window above the others. I wanted a small Windows app that let me do that with one shortcut.

The first version used [Rust and Tauri](https://github.com/Razee4315/Pin-It/tree/legacy-tauri). The 2.x C++ and Qt sources remain in [src](src/) and [tests](tests/) for reference. Current development happens in [rust](rust/).

</details>

[Contribute](CONTRIBUTING.md) · [Report an issue](https://github.com/Razee4315/Pin-It/issues) · [Release notes](CHANGELOG.md) · [Contact](mailto:saqlainrazee@gmail.com)

<p align="center">
  <a href="https://razee4315.github.io/Pin-It/#campsite">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/readme/campsite-dark.webp">
      <img src=".github/readme/campsite-light.webp" width="100%" alt="The orange camper parked by the lake. Visit the PinIt campsite.">
    </picture>
  </a>
</p>

<p align="center">
  Free and open source under the <a href="LICENSE">Apache 2.0 license</a> · Made by <a href="https://github.com/Razee4315">Saqlain Abbas</a>
</p>
