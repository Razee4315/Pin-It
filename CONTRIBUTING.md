# Contributing to PinIt

Thanks for your interest in improving PinIt! ❤️ All contributions — bug reports,
ideas, docs, and code — are welcome.

This project is governed by our [Code of Conduct](CODE_OF_CONDUCT.md). By
participating, you agree to uphold it. Report unacceptable behaviour to
<saqlainrazee@gmail.com>.

## Reporting bugs / requesting features

Search the [existing issues](https://github.com/Razee4315/Pin-It/issues) first.
If nothing matches, open a new one using the issue templates. For bugs, please
include your Windows version, PinIt version (**About** at the bottom of the PinIt
window, or tray icon → About PinIt), steps to reproduce,
and — if possible — the log at `%LOCALAPPDATA%\PinIt\pinit.log`.

## Development setup

**Prerequisites**

- [Rust](https://rustup.rs/) 1.88 or newer with the MSVC toolchain (the default on Windows)

**Build & test**

```bash
git clone https://github.com/Razee4315/Pin-It.git
cd Pin-It
cd rust
cargo test
cargo run
```

Set `PINIT_DEV=1` to run a development build next to an installed PinIt
without touching its pins or settings (see [`rust/README.md`](rust/README.md)).
See the README for packaging with Inno Setup.

## Code style & conventions

- The app lives in `rust/`. The C++ sources in `src/` and `tests/` are the old
  2.x build, kept for reference; changes go in `rust/`.
- Keep `cargo build` and `cargo clippy` warning-clean.
- Add or update the unit tests next to the code you change; CI runs
  `cargo test` on every push.
- Keep the architecture's separation: calls on other apps' windows in
  `win.rs`, pin bookkeeping in `pins.rs`, the tray and hotkeys in `host.rs`,
  the UI in `ui/*.slint`. `rust/README.md` lists what each file does.
- Match the surrounding code's naming and style.

## Pull requests

1. Branch off `main`.
2. Keep PRs focused; write a clear description of the change and why.
3. Make sure the build is clean and tests pass before pushing.
