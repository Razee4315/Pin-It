# Changelog

All notable changes to PinIt are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Upgrade notes
- Setup now offers to close a running PinIt, and your pins are kept. Closing 3.0.0
  or 3.1.0 takes half a minute. Don't use **Quit** in the tray menu for it: that
  forgets the pins, as before.

### Fixed
- Upgrading while PinIt was running cost you your pins: Setup asked you to close
  PinIt, and the only way to do that, **Quit** in the tray menu, forgets them.
- One unreadable value in a saved pin deleted that pin without a word. Now only
  that value falls back to its default, and the original file is kept as
  `pinned.json.corrupt`.
- If another program kept `pinned.json` open for more than a second while PinIt
  started, all pins and settings were replaced with an empty list and the
  defaults. PinIt now saves nothing until it can read the file, and then goes on
  with the pins and settings in it.
- When an installer asked PinIt to close, it let go of every pinned window and lost
  its tray icon, but kept running. It now closes and keeps the pins for next time.
- At logoff or shutdown, a pinned app that Windows closed before PinIt lost its
  pin. PinIt now asks Windows to be closed first.
- **Quit** in the tray menu didn't say that it also forgets the waiting pins.
- PinIt started slowly with many pins, and the window picker opened slowly with
  many windows, most of all while an app was busy. Both now show at once, and the
  app icons follow.

## [3.1.0]

### Upgrade notes
- Pinned windows now have a thin border. To go without, clear **Show a border
  around pinned windows** in Settings.
- Pins and settings carry over. `pinned.json` gains `show_border`, `window` and,
  per pin, `app`; older versions ignore them.

### Added
- A border around every pinned window, so you can tell what is pinned.
- A badge on the window says what happened: "Pinned", "Unpinned", the new
  opacity while you press the opacity keys, or why something didn't work.
- **Undo** after unpinning a window, unpinning all, or forgetting a waiting pin.
- Change a shortcut by clicking it and pressing the new keys. Backspace switches
  a shortcut off. Number pad keys work too.
- A waiting pin whose window has a new title can be pointed at the right window
  with the magnifier on its row.
- Click a row to switch to its window.
- The empty list explains how to pin, unpin and fade, with your own keys.
- With your first pin, PinIt asks once whether to start with Windows, so your pins
  come back after a restart. Until now that was easy to miss.
- Choose PinIt's language in Settings; it changes at once. By default PinIt uses
  the Windows display language.
- Tooltips on every icon, and the full title on every row.
- Apps go by their names ("Google Chrome", not "chrome.exe").
- Pick a window with the arrow keys and Enter. Esc closes any panel.
- PinIt remembers its place and size, and its window can be made wider.
- "Check for updates" in About opens the download page.
- PinIt is translated into Simplified Chinese, Spanish, French, Brazilian
  Portuguese, Russian, Hindi, Bengali, Arabic and Urdu. It follows your
  Windows display language and falls back to English. The Simplified Chinese
  text builds on @darksetyaer's translation in #20.
- Arabic and Urdu show the window right to left, including the tray menu.
- The installer speaks Chinese, Spanish, Brazilian Portuguese, Russian, French
  and Arabic too, where Inno Setup ships that language.

### Changed
- Larger text and controls, and a slightly larger window. The opacity slider has
  its own line: more than twice as long, thicker, easier to grab, and it moves in
  steps of 5%. The buttons next to it are bigger too.
- If another app owns the keys for pinning, the main window says so; for the
  other shortcuts, a dot marks the keyboard button.

### Fixed
- A pin saved while the title had a mark such as `*` (unsaved changes), `●` or
  `(3)` waited forever after a restart.
- After a restart PinIt could pin the wrong one of two windows with the same
  title, such as two files called Notes.txt. It now asks you to choose.
- A saved window that opened behind others stayed "Waiting" until you clicked it.
- After a crash, a window whose title had changed could stay on top, faded and
  out of the mouse's reach even after **Unpin all**.
- The first steps told you to press the pin shortcut even when another app has it.
- PinIt disappeared behind a large window it had just pinned.
- PinIt froze while an app it had pinned, or was asked to pin, was not
  responding.
- Unpinning a window that sets its own transparency left it fully solid. Fading
  one that can't be faded said the window no longer exists.
- Moving the opacity back to 100% leaves an ordinary window behind.
- One unreadable value in `pinned.json`, or a moment in which another program had
  the file open, could cost all pins and settings.
- A shutdown or a theme change at the wrong moment could close PinIt.
- App icons and PinIt's own logo looked pixelated, in the window as well as in the
  title bar, on the taskbar and in the tray.
- Windows 10 showed PinIt in Arial instead of Segoe UI.
- The tray icon hid a PinIt window that was behind others instead of bringing it
  forward.
- "Start PinIt with Windows" ignored that Task Manager had switched it off, and
  a portable copy that was moved no longer started.
- The outline flashed on every row the pointer passed, and could stay on screen
  when the window closed.
- Tab no longer reaches controls hidden behind a panel.
- Store apps show their own name instead of "ApplicationFrameHost.exe".
- PinIt running as administrator reacts to a second launch and puts its tray icon
  back after Explorer restarts.
- Swapping keys between two shortcuts, or pressing **Defaults** after changing
  one, no longer says another app already uses the keys.
- PinIt could close itself when Windows began shutting down or signing out
  while PinIt was busy with another app's window.
- Two pinned windows of one app with the same title (two "Untitled - Notepad"
  windows) are both pinned again after a restart, not just the first.

## [3.0.0]

PinIt is rewritten in Rust with a [Slint](https://slint.dev) interface. It no
longer uses Qt; the C++ sources stay in the repository for reference.

### Upgrade notes
- Your pins and settings carry over: 3.0.0 reads and writes the same
  `pinned.json` as 2.x.
- PinIt is now one `PinIt.exe` (about 9.5 MB) instead of an exe plus 21 Qt
  files (35.8 MB). It also uses less memory.
- Building from source needs Rust, not Qt: see `rust/README.md`.

### Changed
- A smaller window (340×350). Settings, shortcuts and About open as panels
  inside it instead of sitting on the main window.
- The window picker shows each app's icon.
- A shortcut another app already uses is marked in the shortcut editor
  instead of with a warning on the main window.

## [2.2.0]

### Upgrade notes
- Pins now survive a restart even when PinIt starts before your apps: saved
  pins whose window isn't open yet show as **Waiting** and are pinned again as
  soon as that window opens with the same title. (2.1.1 lost all pins on every
  exit, including shutdown.)
- Pin/unpin **notifications are off by default**; a brief outline around the
  window confirms the action instead. Turn notifications back on with
  "Show a notification when pinning".
- Every global shortcut must now include **Win, Ctrl or Alt**. A shortcut saved
  with only Shift is reported as unavailable — pick new keys in Edit shortcuts.
- PinIt follows the Windows light/dark setting and uses Qt's Fusion style, so
  check boxes and lists look slightly different.
- `pinned.json` gains new keys (`show_notifications`, and per pin
  `click_through`, `was_layered`, `was_topmost`, `was_click_through`). Older
  files load unchanged; no migration step.
- Building from source now needs **Qt 6.5 or newer**. Qt Network is no longer
  used. No new environment variables.

### Features
- On-screen outline around a window when it is pinned, unpinned, re-pinned
  after a restart, or when the pointer rests on its row in the list
  (F-02, M-01).
- Saved pins wait for their window after a restart instead of being dropped
  (F-12, M-02).
- Click-through: let mouse clicks pass through a pinned window (M-08).
- Dark theme that follows the Windows colour mode (M-10).
- Tray menu lists the pinned windows (click to unpin), plus "Pin a window…",
  "Unpin all" and "Check for updates…" (M-05, M-04, M-09).
- "Unpin all" and "About" buttons in the window (M-04, F-36).
- Window picker with search, window icons and empty states; it only lists real
  application windows (F-22, F-21).
- Shortcut editor: F1–F24, arrows, Space and punctuation keys; Restore
  Defaults; only accepts a set that Windows actually registered and says which
  shortcut another app owns (F-30, M-07, F-26).
- Standing warning in the window and tray tooltip while a shortcut is
  unavailable (F-03).
- Optional pin notifications, off by default (M-06).
- Window grows in height to show more pins (F-15).

### Fixes
- Pins survive a Windows restart again, including when the other apps close
  before PinIt; a cancelled shutdown no longer leaves PinIt thinking the
  session is ending (F-09).
- Restoring only re-pins a window whose app and title both match (F-13).
- The pin hotkey no longer pins the desktop, taskbar, Start or PinIt itself
  (F-01).
- A long window title no longer pushes the unpin button out of the list
  (F-14).
- Unpinning keeps an app's own always-on-top (F-05); a window re-pinned after
  a crash is fully restored on unpin (F-24).
- Tray: double-click no longer opens and hides the window; a click brings a
  buried window forward; Quit says how many windows it unpins (F-04, F-07,
  F-32).
- The list follows window title changes, keeps pin order, keeps the slider in
  sync with the opacity hotkeys and updates rows in place (F-06, F-19, F-16,
  F-20).
- Opacity hotkeys repeat while held, and explain themselves on an unpinned
  window (F-18, F-17).
- Shortcuts must include Win, Ctrl or Alt; a hand-edited key the editor
  doesn't know is kept, not replaced by "A" (F-25, F-30).
- "Start PinIt with Windows" reflects the real Run registry entry and repairs
  a moved portable copy (F-27).
- The cheat-sheet and empty-state hint stay correct after rebinding (F-28,
  F-29).
- Messages appear inside the window when it is in front or when there is no
  tray (F-10).
- A second launch brings the running PinIt to the front (F-34).
- The installer detects a running PinIt and always removes the autostart entry
  on uninstall (F-33).
- A failed save is written to the log; a corrupt `pinned.json` is backed up
  (F-41).
- Website: content visible without JavaScript, SmartScreen guidance, video
  controls and no autoplay under reduced motion, accurate restart wording and
  fresh screenshots (F-38, F-39, F-40, F-43).
- Tooltip reads "1 window pinned" (F-35).

### Performance
- Smaller download: Qt Network, Qt Svg and unused Qt plugins are no longer
  bundled (about 4 MB less unpacked) (O-01, O-02).
- Smaller executable icon resource (O-03); settings file read once instead of
  before every save (O-05).
- Pins are re-asserted the moment another window comes to the front (F-08).
- Website: no Google Fonts request; README GIF and social image roughly halved
  and a third smaller (O-08, O-06, O-07).

### Accessibility
- Text contrast at least 4.5:1 in both themes, visible keyboard focus, a
  top-to-bottom tab order, and screen-reader names for every row control and
  shortcut setting (F-23, F-31).
- In-window messages and dialog errors are announced to screen readers (F-10,
  F-31).

### Security and privacy
- Window titles are no longer written to `pinit.log` (F-37).
- CI: read-only token by default, write access only in the tag-gated release
  job, third-party actions pinned to commit SHAs; releases include
  `SHA256SUMS.txt` and a stable-named `PinIt-setup-x64.exe` (F-42).

### Cleanup
- Dead code and unused includes/libraries removed; one window-handle type;
  shared helpers for the data folder, shortcut chips and the unpin path; no
  sentinel strings; colours only in the theme (C-01 – C-07, C-10 – C-17).
- New unit tests for saved-pin matching, shell windows, shortcut keys,
  autostart and `pinned.json` (19 tests, up from 7) (C-18).
- Earlier, unreleased fixes from PRs #14–#16: compact one-line pinned rows, a
  soft tick sound, debounced opacity saves, corrupt-file backup, quitting when
  no tray is available, silent restore at startup.

Full audit tracker: [AUDIT_PROGRESS.md](AUDIT_PROGRESS.md).

## [2.1.1]

### Changed
- Quitting PinIt now **forgets all pins** — on exit, every pinned window is
  un-topmosted and reset to full opacity, and the saved pin list is cleared so
  nothing is re-pinned on the next launch. (Closing to the tray still keeps
  pins live.) This reverses the "re-pin on next launch" behaviour from 2.1.0.

## [2.1.0]

### Added
- **Edit Shortcuts dialog** — rebind all global hotkeys from the UI (modifier
  checkboxes + key), with conflict and duplicate validation. No more hand-editing
  `pinned.json`.

### Fixed
- Pinned windows are now **restored on exit** — quitting PinIt no longer leaves
  other apps' windows stuck always-on-top or translucent. (Saved pins are kept,
  so they're re-pinned on the next launch.)

## [2.0.0]

Complete rewrite of PinIt as a native **C++ / Qt 6** application (the previous
Rust + Tauri implementation is archived on the `legacy-tauri` branch).

### Added
- Native C++/Qt 6 Widgets app talking directly to the Win32 API.
- Global-hotkey pinning, per-window opacity, system tray, pin persistence, and
  Windows 11 topmost re-enforcement (feature parity with the Tauri version).
- About dialog (version, author, links) from the tray menu.
- Executable file metadata (version/company/description) via `VERSIONINFO`.
- Pin confirmation sound (system beep), toggleable in settings.
- File logging to `%LOCALAPPDATA%\PinIt\pinit.log` for diagnostics.
- Unit tests (opacity conversion, shortcut parsing) run in CI.
- CMake build, `windeployqt` bundling, Inno Setup installer, and a GitHub
  Actions pipeline that builds the installer + portable ZIP on every push and
  publishes a Release on version tags.

### Changed
- Autostart now launches hidden in the tray (`--minimized`) instead of opening
  the window on every login.
- A second launch now focuses the running instance instead of exiting silently.
- The re-enforce timer only runs while windows are pinned (zero idle CPU).
- Version is single-sourced from CMake into the app, the installer, and the exe
  metadata.

[3.1.0]: https://github.com/Razee4315/Pin-It/releases/tag/v3.1.0
[3.0.0]: https://github.com/Razee4315/Pin-It/releases/tag/v3.0.0
[2.2.0]: https://github.com/Razee4315/Pin-It/releases/tag/v2.2.0
[2.1.1]: https://github.com/Razee4315/Pin-It/releases/tag/v2.1.1
[2.1.0]: https://github.com/Razee4315/Pin-It/releases/tag/v2.1.0
[2.0.0]: https://github.com/Razee4315/Pin-It/releases/tag/v2.0.0
