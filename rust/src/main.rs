//! PinIt — keep any window always on top on Windows.
//!
//! main wires the pieces together: the Slint window (ui/app.slint), the pin
//! bookkeeping (pins), the hidden helper window that owns the tray icon and
//! the hotkeys (host), and pinned.json (store).

#![windows_subsystem = "windows"]

mod autostart;
mod border;
mod flash;
mod host;
mod lang;
mod logfile;
mod pins;
mod scale;
mod shortcuts;
mod store;
mod win;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{CloseRequestResponse, ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};

use crate::pins::{PinError, Pins, Removed};
use crate::win::Hwnd;

slint::include_modules!();

/// "-dev" when PINIT_DEV is set: a development build then uses its own data
/// folder, Run-key value and single-instance lock, so it can run next to an
/// installed PinIt without touching it.
pub fn instance_suffix() -> &'static str {
    static SUFFIX: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    SUFFIX.get_or_init(|| if std::env::var_os("PINIT_DEV").is_some_and(|v| !v.is_empty()) { "-dev" } else { "" })
}

const HOTKEY_PIN: i32 = 1;
const HOTKEY_OPACITY_UP: i32 = 2;
const HOTKEY_OPACITY_DOWN: i32 = 3;
const HOTKEY_WINDOW: i32 = 4;
const OPACITY_STEP: i32 = 10;
/// App icons in the lists, and PinIt's logo in the header and in About.
const ICON_SIZE: f32 = 20.0;
const LOGO_SIZE: f32 = 22.0;
const ABOUT_LOGO_SIZE: f32 = 36.0;

const TOAST_TIME: Duration = Duration::from_millis(3200);
/// With an Undo button: time to notice it, read it and reach it.
const UNDO_TIME: Duration = Duration::from_secs(8);

const MENU_SHOW: u32 = 1;
const MENU_PICK: u32 = 2;
const MENU_UNPIN_ALL: u32 = 3;
const MENU_QUIT: u32 = 4;
const MENU_PINNED: u32 = 100;

/// The shortcut actions, in the order of the editor and of `Tr.action`.
/// English names, for the log.
const ACTIONS: [&str; 4] = ["Pin / unpin window", "Increase opacity", "Decrease opacity", "Show / hide PinIt"];

#[derive(Clone, Copy, PartialEq)]
enum RowKey {
    Live(Hwnd),
    Waiting(usize),
}

struct App {
    me: std::rc::Weak<RefCell<App>>,
    ui: slint::Weak<AppWindow>,
    pins: Pins,
    state: store::State,
    rows: Vec<RowKey>,
    row_model: Rc<VecModel<PinRow>>,
    icons: HashMap<Hwnd, Option<Image>>,
    /// The pinned windows whose icon was asked for, at the present scale.
    icons_asked: Vec<Hwnd>,
    /// One for the list, one for the picker: a thread fetching icons ends when
    /// its job is replaced by a new one.
    pin_icons_job: Arc<()>,
    picker_icons_job: Arc<()>,
    picker: Vec<(win::WindowInfo, Option<Image>)>,
    picker_shown: Vec<usize>,
    pick_model: Rc<VecModel<PickItem>>,
    edit_model: Rc<VecModel<ShortcutEdit>>,
    /// Actions (indexes into ACTIONS) whose keys Windows refused.
    hotkey_problems: Vec<usize>,
    /// The action whose new keys the user is pressing in the shortcut editor.
    recording: Option<usize>,
    /// The waiting pin the open window picker is choosing a window for.
    adopting: Option<usize>,
    /// What the toast's Undo button brings back.
    undo: Option<Removed>,
    visible: bool,
    /// Runs until pinned.json could be read, if it was in use at the start.
    load_timer: slint::Timer,
    reenforce_timer: slint::Timer,
    save_timer: slint::Timer,
    toast_timer: slint::Timer,
    settle_timer: slint::Timer,
}

type Shared = Rc<RefCell<App>>;

thread_local! {
    /// The app, for what other threads send to the UI thread.
    static APP: RefCell<std::rc::Weak<RefCell<App>>> = const { RefCell::new(std::rc::Weak::new()) };
}

/// Run `f` on the app. While PinIt waits on another app's window (a
/// SetWindowPos call), Windows can deliver messages to PinIt that end up here
/// with the app already in use; `f` then runs as soon as that call has
/// returned. Borrowing it a second time would end PinIt.
fn with(app: &Shared, f: impl FnOnce(&mut App) + 'static) {
    if let Ok(mut a) = app.try_borrow_mut() {
        return f(&mut a);
    }
    let app = app.clone();
    slint::Timer::single_shot(Duration::ZERO, move || with(&app, f));
}

fn main() {
    logfile::init();
    logfile::info!("PinIt {} starting", env!("CARGO_PKG_VERSION"));
    if host::hand_off_to_running_instance() {
        logfile::info!("Another instance is running; asked it to show");
        return;
    }
    let start_hidden = std::env::args().any(|a| a == "--minimized");

    let ui = AppWindow::new().expect("could not create the PinIt window");
    let loaded = store::load();
    let in_use = loaded.is_none();
    let state = loaded.unwrap_or_default();
    apply_language(&ui, state.settings.language.as_deref());
    let app: Shared = Rc::new_cyclic(|me| RefCell::new(App {
        me: me.clone(),
        ui: ui.as_weak(),
        pins: Pins::default(),
        state,
        rows: Vec::new(),
        row_model: Rc::new(VecModel::default()),
        icons: HashMap::new(),
        icons_asked: Vec::new(),
        pin_icons_job: Arc::default(),
        picker_icons_job: Arc::default(),
        picker: Vec::new(),
        picker_shown: Vec::new(),
        pick_model: Rc::new(VecModel::default()),
        edit_model: Rc::new(VecModel::default()),
        hotkey_problems: Vec::new(),
        recording: None,
        adopting: None,
        undo: None,
        visible: false,
        load_timer: slint::Timer::default(),
        reenforce_timer: slint::Timer::default(),
        save_timer: slint::Timer::default(),
        toast_timer: slint::Timer::default(),
        settle_timer: slint::Timer::default(),
    }));
    APP.set(Rc::downgrade(&app));

    {
        let a = app.borrow();
        ui.set_pins(ModelRc::from(a.row_model.clone()));
        ui.set_pick_items(ModelRc::from(a.pick_model.clone()));
        ui.set_shortcut_edits(ModelRc::from(a.edit_model.clone()));
        ui.set_version(env!("CARGO_PKG_VERSION").into());
        ui.set_language_names(key_model(lang::CHOICES.iter().map(|c| c.1.to_string()).collect()));
        a.show_settings();
    }
    autostart::repair();

    {
        let app = app.clone();
        host::create(move |event| on_host_event(&app, event));
    }
    host::add_tray("PinIt");

    let shortcuts = app.borrow().state.settings.shortcuts.clone();
    let failed = apply_shortcuts(&shortcuts);
    if !failed.is_empty() {
        logfile::warning!("Hotkeys unavailable: {}", failed.iter().map(|&i| ACTIONS[i]).collect::<Vec<_>>().join(", "));
    }
    app.borrow_mut().hotkey_problems = failed;

    // Pins from last time: open windows are re-pinned now, the rest wait.
    {
        let mut a = app.borrow_mut();
        let saved = std::mem::take(&mut a.state.pins);
        a.pins.restore(saved);
        a.save_now();
        a.refresh_shortcut_views();
        a.scale_changed(); // fills the list too
    }

    connect_ui(&ui, &app);

    {
        let app = app.clone();
        ui.window().on_close_requested(move || {
            with(&app, App::window_closed);
            CloseRequestResponse::HideWindow
        });
    }

    if in_use {
        let again = app.clone();
        app.borrow().load_timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
            with(&again, App::load_again);
        });
    }

    if !start_hidden {
        app.borrow_mut().show_window();
    }

    slint::run_event_loop_until_quit().expect("event loop failed");
}

fn connect_ui(ui: &AppWindow, app: &Shared) {
    /// `ui.on_x(|args| app.method(args))`, with the app borrowed safely.
    macro_rules! on {
        ($event:ident($($arg:ident),*) => $body:expr) => {{
            let app = app.clone();
            ui.$event(move |$($arg),*| {
                #[allow(clippy::redundant_closure_call)]
                with(&app, move |a: &mut App| ($body)(a))
            });
        }};
    }

    on!(on_open_picker() => |a: &mut App| a.open_picker(None));
    on!(on_filter_changed(_text) => |a: &mut App| a.filter_picker());
    on!(on_pick(i) => |a: &mut App| a.pick(i as usize));
    on!(on_choose_window(i) => |a: &mut App| a.choose_window(i as usize));
    on!(on_set_opacity(i, v) => |a: &mut App| {
        if let Some(RowKey::Live(hwnd)) = a.row(i) {
            let result = a.pins.set_opacity(hwnd, v).map(|_| ());
            a.after_look_change(result);
        }
    });
    on!(on_toggle_click_through(i) => |a: &mut App| {
        if let Some(RowKey::Live(hwnd)) = a.row(i) {
            let on = !a.pins.get(hwnd).is_some_and(|p| p.click_through);
            let result = a.pins.set_click_through(hwnd, on);
            let ok = result.is_ok();
            a.after_look_change(result);
            if ok {
                a.toast(&a.tr(|t| t.invoke_clicks(on)));
            }
        }
    });
    on!(on_unpin(i) => |a: &mut App| a.unpin_row(i));
    on!(on_activate(i) => |a: &mut App| {
        if let Some(RowKey::Live(hwnd)) = a.row(i) {
            flash::hide();
            win::activate(hwnd);
        }
    });
    on!(on_row_hovered(i, hovered) => |a: &mut App| match (hovered, a.row(i)) {
        (true, Some(RowKey::Live(hwnd))) => flash::show(hwnd, flash::Kind::Hover),
        _ => flash::end_hover(),
    });
    on!(on_unpin_all() => |a: &mut App| a.unpin_all());
    on!(on_toast_action() => |a: &mut App| a.undo());
    on!(on_setting_changed(name, on) => |a: &mut App| a.change_setting(name.as_str(), on));
    on!(on_answer_restart(yes) => |a: &mut App| a.answer_restart(yes));
    on!(on_choose_language(i) => |a: &mut App| a.choose_language(i));
    on!(on_open_settings() => |a: &mut App| {
        // It can be changed outside PinIt, in Task Manager for one.
        if let Some(ui) = a.ui() {
            ui.set_autostart(autostart::is_enabled());
            ui.set_settings_open(true);
        }
    });
    on!(on_open_shortcuts() => |a: &mut App| a.open_shortcut_editor());
    on!(on_record(i) => |a: &mut App| a.start_recording(i as usize));
    on!(on_keys_pressed() => |a: &mut App| a.keys_pressed());
    on!(on_stop_recording() => |a: &mut App| a.stop_recording());
    on!(on_clear_shortcut() => |a: &mut App| a.change_shortcut(String::new()));
    on!(on_restore_default_shortcuts() => |a: &mut App| a.restore_default_shortcuts());
    on!(on_scale_changed() => |a: &mut App| a.scale_changed());
    on!(on_theme_changed() => |a: &mut App| a.style_title_bar());
    ui.on_open_url(|url| host::open_url(&url));
}

fn on_host_event(app: &Shared, event: host::Event) {
    use host::Event::*;
    if let TrayMenu { x, y } = event {
        return tray_menu(app, x, y);
    }
    with(app, move |a| match event {
        Hotkey(HOTKEY_PIN) => a.toggle(win::foreground_window(), true),
        Hotkey(id @ (HOTKEY_OPACITY_UP | HOTKEY_OPACITY_DOWN)) => {
            let delta = if id == HOTKEY_OPACITY_UP { OPACITY_STEP } else { -OPACITY_STEP };
            let fg = win::foreground_window();
            match a.pins.adjust_opacity(fg, delta) {
                Ok(percent) => {
                    flash::badge(fg, flash::Kind::Pinned, &format!("{percent}%"));
                    a.update_rows_in_place();
                    a.save_soon();
                }
                Err(e) => a.explain(fg, &e),
            }
        }
        // The hotkey and the tray icon do the same: bring PinIt up, or put it
        // away when it is already in front.
        Hotkey(HOTKEY_WINDOW) | TrayActivate => {
            let in_front = a.visible && a.main_hwnd().is_some_and(win::is_in_front);
            if in_front {
                a.hide_window();
            } else {
                a.show_window();
            }
        }
        Hotkey(_) | TrayMenu { .. } => {}
        ShowRequested => a.show_window(),
        ForegroundChanged => {
            a.reenforce();
            a.follow_foreground();
            a.look_again();
        }
        SessionEnding => {
            a.pins.set_session_ending(true);
            a.save_now();
        }
        SessionEndCancelled => a.pins.set_session_ending(false),
        SessionEnded => {
            // Normally set by SessionEnding already; set it again in case that
            // one had to wait, so release_all keeps the pins for next time.
            a.pins.set_session_ending(true);
            logfile::info!("Asked to close: restored {} window(s), keeping the pins", a.pins.pinned().len());
            a.shut_down();
            // At logoff Windows ends PinIt anyway, but an installer that asks
            // it to close (through the Restart Manager) waits for it to go.
            let _ = slint::quit_event_loop();
        }
    });
}

fn tray_menu(app: &Shared, x: i32, y: i32) {
    // Build the menu, then let go of the app: the menu runs a modal loop.
    let (items, pinned, rtl): (Vec<host::MenuItem>, Vec<Hwnd>, bool) = {
        let Ok(a) = app.try_borrow() else { return };
        let count = a.pins.count() as i32;
        let [show, pick, unpin_all, quit] = a
            .tr(|t| [t.invoke_tray_show(), t.invoke_tray_pick(), t.invoke_tray_unpin_all(), t.invoke_tray_quit(count)])
            .map(String::from);
        let mut items = vec![
            host::MenuItem::Command { id: MENU_SHOW, text: show, checked: false, enabled: true },
            host::MenuItem::Separator,
        ];
        let pinned: Vec<Hwnd> = a.pins.pinned().iter().map(|p| p.hwnd).collect();
        for (i, p) in a.pins.pinned().iter().enumerate() {
            let mut title: String = p.title.chars().take(48).collect();
            if p.title.chars().count() > 48 {
                title.push('…');
            }
            items.push(host::MenuItem::Command { id: MENU_PINNED + i as u32, text: title, checked: true, enabled: true });
        }
        if !pinned.is_empty() {
            items.push(host::MenuItem::Separator);
        }
        items.push(host::MenuItem::Command { id: MENU_PICK, text: pick, checked: false, enabled: true });
        items.push(host::MenuItem::Command {
            id: MENU_UNPIN_ALL,
            text: unpin_all,
            checked: false,
            enabled: a.pins.is_active(),
        });
        items.push(host::MenuItem::Separator);
        items.push(host::MenuItem::Command { id: MENU_QUIT, text: quit, checked: false, enabled: true });
        let rtl = a.ui().is_some_and(|ui| ui.global::<Locale>().get_rtl());
        (items, pinned, rtl)
    };
    let (x, y) = if x == 0 && y == 0 { host::cursor_pos() } else { (x, y) };
    let Some(choice) = host::popup_menu(&items, x, y, MENU_SHOW, rtl) else { return };

    with(app, move |a| match choice {
        MENU_SHOW => a.show_window(),
        MENU_PICK => {
            a.show_window();
            a.open_picker(None);
        }
        MENU_UNPIN_ALL => a.unpin_all(),
        MENU_QUIT => {
            let (live, waiting) = (a.pins.pinned().len(), a.pins.pending().len());
            logfile::info!("Manual quit: restored {live} window(s), forgot {} pin(s)", live + waiting);
            a.remember_placement();
            a.shut_down();
            let _ = slint::quit_event_loop();
        }
        id if id >= MENU_PINNED => {
            if let Some(&hwnd) = pinned.get((id - MENU_PINNED) as usize) {
                a.toggle(hwnd, true);
            }
        }
        _ => {}
    });
}

/// Slint would pick a language from the regional format; PinIt follows the
/// setting, or the Windows display language.
fn apply_language(ui: &AppWindow, setting: Option<&str>) {
    let language = lang::choose(setting);
    if let Err(e) = slint::select_bundled_translation(language.code) {
        logfile::warning!("Couldn't switch to language {:?}: {e}", language.code);
        return;
    }
    // Segoe UI Variable came with Windows 11. Without it Windows 10 would show
    // PinIt in Arial.
    let font = match language.font() {
        "" if !win::is_windows_11() => "Segoe UI",
        font => font,
    };
    ui.global::<Locale>().set_rtl(language.rtl);
    ui.global::<Locale>().set_font(font.into());
}

/// Let go of every hotkey, so all keys reach the shortcut editor.
fn release_shortcuts() {
    for id in [HOTKEY_PIN, HOTKEY_OPACITY_UP, HOTKEY_OPACITY_DOWN, HOTKEY_WINDOW] {
        host::unregister_hotkey(id);
    }
}

/// Make a shortcut set live. Returns the actions (indexes into ACTIONS)
/// Windows refused (another app owns the keys) or that aren't valid. An
/// action without keys is switched off, which is fine.
fn apply_shortcuts(s: &store::Shortcuts) -> Vec<usize> {
    // Let go of every key first. Registering one action at a time fails when
    // two actions swap keys (or Defaults puts back keys another action now
    // uses): its new keys are still held by the other action, and Windows
    // reports them as taken by "another app".
    release_shortcuts();
    let ids = [HOTKEY_PIN, HOTKEY_OPACITY_UP, HOTKEY_OPACITY_DOWN, HOTKEY_WINDOW];
    let mut failed = Vec::new();
    for (action, (id, keys)) in ids.into_iter().zip(s.all()).enumerate() {
        let ok = match shortcuts::parse(keys) {
            _ if keys.is_empty() => true,
            Some((mods, vk)) if shortcuts::has_safe_modifier(mods) => host::register_hotkey(id, mods, vk),
            _ => false,
        };
        if !ok {
            failed.push(action);
        }
    }
    failed
}

fn key_model(keys: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(keys.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn to_image(rgba: Vec<u8>, size: u32) -> Image {
    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, size, size);
    Image::from_rgba8_premultiplied(buffer)
}

fn initial_and_tint(app: &str, process: &str) -> (SharedString, slint::Color) {
    const TINTS: [u32; 6] = [0xd8c6f0, 0xffe08a, 0xc3e4cf, 0xf6cab8, 0xbedcf2, 0xf2cfe2];
    let initial = app.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or("?".into());
    let hash = process.to_lowercase().bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let [_, r, g, b] = TINTS[hash as usize % TINTS.len()].to_be_bytes();
    (initial.into(), slint::Color::from_rgb_u8(r, g, b))
}

impl App {
    fn ui(&self) -> Option<AppWindow> {
        self.ui.upgrade()
    }

    /// Text from the `Tr` global in ui/strings.slint, in the UI language.
    fn tr<R: Default>(&self, f: impl FnOnce(&Tr<'_>) -> R) -> R {
        self.ui().map(|ui| f(&ui.global::<Tr>())).unwrap_or_default()
    }

    fn error_text(&self, e: &PinError) -> String {
        self.tr(|t| match e {
            PinError::NoWindow => t.invoke_no_window(),
            PinError::Gone => t.invoke_window_gone(),
            PinError::NotPinnable => t.invoke_not_pinnable(),
            PinError::Blocked(app) => t.invoke_blocked(app.as_str().into()),
            PinError::NotPinned => t.invoke_not_pinned(),
            PinError::NotResponding(app) => t.invoke_not_responding(app.as_str().into()),
            PinError::CannotFade => t.invoke_cannot_fade(),
        })
        .into()
    }

    fn row(&self, i: i32) -> Option<RowKey> {
        self.rows.get(usize::try_from(i).ok()?).copied()
    }

    fn main_hwnd(&self) -> Option<Hwnd> {
        let ui = self.ui()?;
        let handle = ui.window().window_handle();
        match handle.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        }
    }

    /// Pixels on the screen for a length in the UI.
    fn pixels(&self, length: f32) -> u32 {
        let scale = self.ui().map_or(1.0, |ui| ui.window().scale_factor());
        (length * scale).round().max(1.0) as u32
    }

    /// The window is shown at another scale (or for the first time): draw every
    /// picture anew in its exact size.
    fn scale_changed(&mut self) {
        let Some(ui) = self.ui() else { return };
        if let Some(logo) = ui.get_logo_source().to_rgba8_premultiplied()
            && logo.width() == logo.height()
        {
            let draw = |size: u32| to_image(scale::resize(logo.as_bytes(), logo.width(), size), size);
            ui.set_logo(draw(self.pixels(LOGO_SIZE)));
            ui.set_about_logo(draw(self.pixels(ABOUT_LOGO_SIZE)));
        }
        // A row keeps its old icon until the new one is there.
        self.icons_asked.clear();
        self.pin_icons_job = Arc::default();
        self.pins_changed();
        if ui.get_picker_open() {
            self.fetch_picker_icons();
        }
        if let Some(hwnd) = self.main_hwnd() {
            win::set_own_icon(hwnd);
        }
    }

    /// Fetch the icons of `windows` on a thread of their own, so PinIt never
    /// waits for a busy app. Each goes to `arrived` as soon as it is there,
    /// unless `job` has been replaced by then.
    fn fetch_icons(&self, job: &Arc<()>, windows: Vec<Hwnd>, arrived: fn(&mut App, Hwnd, Option<Image>)) {
        if windows.is_empty() {
            return;
        }
        let size = self.pixels(ICON_SIZE);
        let job = Arc::downgrade(job);
        let work = move || {
            for hwnd in windows {
                if job.strong_count() == 0 {
                    return;
                }
                let pixels = win::window_icon_rgba(hwnd, size);
                let job = job.clone();
                let sent = slint::invoke_from_event_loop(move || {
                    let Some(app) = APP.with_borrow(|app| app.upgrade()) else { return };
                    with(&app, move |a| {
                        // At another scale `scale_changed` asks again.
                        if job.strong_count() > 0 && a.pixels(ICON_SIZE) == size {
                            arrived(a, hwnd, pixels.map(|px| to_image(px, size)));
                        }
                    });
                });
                if sent.is_err() {
                    return; // PinIt is closing
                }
            }
        };
        if let Err(e) = std::thread::Builder::new().spawn(move || win::with_com(work)) {
            logfile::warning!("Couldn't fetch the app icons: {e}");
        }
    }

    fn pin_icon_arrived(&mut self, hwnd: Hwnd, icon: Option<Image>) {
        let key = RowKey::Live(hwnd);
        if self.pins.is_pinned(hwnd) && let Some(i) = self.rows.iter().position(|&row| row == key) {
            self.icons.insert(hwnd, icon);
            self.row_model.set_row_data(i, self.row_for(key));
        }
    }

    fn style_title_bar(&self) {
        let (Some(ui), Some(hwnd)) = (self.ui(), self.main_hwnd()) else { return };
        let c = ui.get_window_color();
        let rgb = ((c.red() as u32) << 16) | ((c.green() as u32) << 8) | c.blue() as u32;
        win::style_title_bar(hwnd, ui.get_dark(), rgb);
    }

    /// Set the switches in Settings as they were saved.
    fn show_settings(&self) {
        let Some(ui) = self.ui() else { return };
        let settings = &self.state.settings;
        ui.set_sound(settings.enable_sound);
        ui.set_notifications(settings.show_notifications);
        ui.set_border(settings.show_border);
        let chosen = settings.language.as_deref();
        ui.set_language(lang::CHOICES.iter().position(|c| Some(c.0) == chosen).map_or(-1, |i| i as i32));
    }

    /// pinned.json was in use when PinIt started. Once it can be read, go on
    /// with the pins and settings in it.
    fn load_again(&mut self) {
        let Ok(mut state) = store::try_load() else { return };
        logfile::info!("pinned.json can be read again: {} pin(s)", state.pins.len());
        self.load_timer.stop();
        self.pins.restore(std::mem::take(&mut state.pins));
        self.state = state;
        self.save_now();
        if let Some(ui) = self.ui() {
            apply_language(&ui, self.state.settings.language.as_deref());
        }
        self.show_settings();
        self.register_shortcuts();
        self.pins_changed();
    }

    fn show_window(&mut self) {
        let Some(ui) = self.ui() else { return };
        // These can change while PinIt sits in the tray.
        ui.set_animations(win::animations_enabled());
        if !self.hotkey_problems.is_empty() && self.recording.is_none() {
            self.register_shortcuts(); // the app that had the keys may be gone
        }
        if !self.visible
            && let Some(p) = self.state.settings.window
        {
            ui.window().set_size(slint::LogicalSize::new(p.width, p.height));
            // A monitor that is gone would leave the window out of reach.
            if win::is_on_a_monitor(p.x + 60, p.y + 10) {
                ui.window().set_position(slint::PhysicalPosition::new(p.x, p.y));
            }
        }
        let _ = ui.show();
        self.visible = true;
        self.style_title_bar();
        if let Some(hwnd) = self.main_hwnd() {
            win::disable_maximize(hwnd);
            win::set_own_icon(hwnd);
            win::force_foreground(hwnd);
        }
        self.stay_in_front();
        self.look_again();
    }

    fn hide_window(&mut self) {
        self.remember_placement();
        self.put_away();
        if let Some(ui) = self.ui() {
            let _ = ui.hide();
        }
        self.save_now();
    }

    /// The user closed the window. PinIt itself goes on in the tray.
    fn window_closed(&mut self) {
        self.remember_placement();
        self.put_away();
        if !self.state.settings.has_seen_tray_notice {
            self.state.settings.has_seen_tray_notice = true;
            let (title, body) = self.tr(|t| (t.invoke_still_running_title(), t.invoke_still_running_body()));
            host::notify(&title, &body);
        }
        self.save_now();
    }

    /// Leave nothing half done in a hidden window.
    fn put_away(&mut self) {
        self.visible = false;
        flash::end_hover();
        self.hide_tip();
        self.stop_recording();
        if let Some(ui) = self.ui() {
            ui.invoke_close_sheets();
        }
    }

    fn hide_tip(&self) {
        if let Some(ui) = self.ui() {
            ui.global::<TipState>().set_text("".into());
        }
    }

    fn remember_placement(&mut self) {
        let (Some(ui), Some(hwnd)) = (self.ui(), self.main_hwnd()) else { return };
        if !self.visible || win::is_minimized(hwnd) {
            return;
        }
        let window = ui.window();
        let (at, size) = (window.position(), window.size().to_logical(window.scale_factor()));
        self.state.settings.window = Some(store::Placement { x: at.x, y: at.y, width: size.width, height: size.height });
    }

    /// Pinned windows are above all others, PinIt's window included. While
    /// the user works in PinIt, keep it above them.
    fn stay_in_front(&self) {
        let Some(ours) = self.main_hwnd().filter(|_| self.visible) else { return };
        let fg = win::foreground_window();
        if fg == 0 {
            return; // in the middle of a switch; `settle` looks again
        }
        if fg == ours {
            if !self.pins.pinned().is_empty() {
                win::set_own_topmost(ours, true, None);
            }
        } else if win::is_topmost(ours) && !win::is_own(fg) {
            win::set_own_topmost(ours, false, Some(fg));
        }
    }

    /// Another window may have come to the front: put PinIt's own windows
    /// where they belong.
    fn follow_foreground(&self) {
        self.stay_in_front();
        border::refresh();
    }

    /// Windows can announce a switch before it reports the new window as the
    /// one in front, and a switch made by a program sometimes isn't announced
    /// at all. So look again shortly, and keep looking for as long as PinIt
    /// holds itself above other windows.
    fn look_again(&self) {
        let me = self.me.clone();
        self.settle_timer.start(slint::TimerMode::Repeated, Duration::from_millis(150), move || {
            if let Some(app) = me.upgrade() {
                with(&app, App::settle);
            }
        });
    }

    fn settle(&mut self) {
        let holding = self.is_looking() && self.main_hwnd().is_some_and(win::is_topmost);
        if !holding && win::foreground_window() != 0 {
            self.settle_timer.stop();
            self.follow_foreground();
        }
    }

    /// Give every window back and take PinIt off the screen.
    fn shut_down(&mut self) {
        border::set(&[]);
        flash::hide_all();
        self.pins.release_all();
        self.save_now();
        host::remove_tray();
    }

    fn is_looking(&self) -> bool {
        self.visible && self.main_hwnd() == Some(win::foreground_window())
    }

    /// Say why something didn't work, where the user is looking: in PinIt, or
    /// on the window they pressed the shortcut in.
    fn explain(&mut self, hwnd: Hwnd, e: &PinError) {
        let text = self.error_text(e);
        if self.is_looking() {
            self.toast(&text);
        } else if win::is_valid_window(hwnd) {
            flash::badge(hwnd, flash::Kind::Unpinned, &text);
        } else {
            host::notify("PinIt", &text);
        }
    }

    fn toast(&mut self, text: &str) {
        self.undo = None;
        self.show_toast(text, false);
    }

    fn toast_with_undo(&mut self, text: &str, removed: Removed) {
        self.undo = Some(removed);
        self.show_toast(text, true);
    }

    fn show_toast(&mut self, text: &str, can_undo: bool) {
        let Some(ui) = self.ui() else { return };
        ui.set_toast_text(text.into());
        ui.set_toast_can_undo(can_undo);
        ui.set_toast_visible(true);
        let me = self.me.clone();
        // Restarting the timer gives each message its full time.
        self.toast_timer.start(
            slint::TimerMode::SingleShot,
            if can_undo { UNDO_TIME } else { TOAST_TIME },
            move || {
                if let Some(app) = me.upgrade() {
                    with(&app, App::hide_toast);
                }
            },
        );
    }

    fn hide_toast(&mut self) {
        self.undo = None;
        if let Some(ui) = self.ui() {
            ui.set_toast_visible(false);
        }
    }

    fn undo(&mut self) {
        if let Some(removed) = self.undo.take() {
            self.pins.bring_back(removed);
            self.save_now();
            self.pins_changed();
        }
        self.hide_toast();
    }

    /// Pin or unpin `hwnd`. `from_hotkey`: the user is looking at that window,
    /// not at PinIt.
    fn toggle(&mut self, hwnd: Hwnd, from_hotkey: bool) {
        let title = win::window_title(hwnd);
        match self.pins.toggle(hwnd) {
            Ok(removed) => self.announce(hwnd, &title, removed, from_hotkey),
            Err(e) => self.explain(hwnd, &e),
        }
    }

    /// Show that `hwnd` was pinned, or unpinned if there is something `removed`.
    fn announce(&mut self, hwnd: Hwnd, title: &str, removed: Option<Removed>, from_hotkey: bool) {
        let pinned = removed.is_none();
        let kind = if pinned { flash::Kind::Pinned } else { flash::Kind::Unpinned };
        flash::show(hwnd, kind);
        if pinned && self.state.settings.enable_sound {
            win::play_pin_sound();
        }
        let say = |title: &str| self.tr(|t| if pinned { t.invoke_pinned(title.into()) } else { t.invoke_unpinned(title.into()) });
        flash::badge(hwnd, kind, &say(""));
        let text = say(title);
        match removed {
            _ if from_hotkey => {
                if self.state.settings.show_notifications {
                    host::notify("PinIt", &text);
                }
            }
            Some(removed) => self.toast_with_undo(&text, removed),
            None => self.toast(&text),
        }
        self.save_now();
        self.pins_changed();
    }

    fn unpin_row(&mut self, i: i32) {
        match self.row(i) {
            Some(RowKey::Live(hwnd)) => self.toggle(hwnd, false),
            Some(RowKey::Waiting(p)) => {
                let title = self.pins.pending().get(p).map(|s| s.title.clone()).unwrap_or_default();
                if let Some(removed) = self.pins.forget_pending(p) {
                    let text = self.tr(|t| t.invoke_unpinned(title.into()));
                    self.toast_with_undo(&text, removed);
                    self.save_now();
                    self.pins_changed();
                }
            }
            None => {}
        }
    }

    fn unpin_all(&mut self) {
        let (count, removed) = self.pins.unpin_all();
        self.save_now();
        self.pins_changed();
        let text = self.tr(|t| t.invoke_unpinned_count(count as i32));
        if count == 0 {
            self.toast(&text);
        } else {
            self.toast_with_undo(&text, removed);
        }
    }

    /// The opacity or click-through of a row was changed, or couldn't be.
    fn after_look_change(&mut self, result: Result<(), PinError>) {
        // Also on failure: it puts the slider back where the window is.
        self.update_rows_in_place();
        match result {
            Ok(()) => self.save_soon(),
            Err(e) => {
                let text = self.error_text(&e);
                self.toast(&text);
            }
        }
    }

    fn change_setting(&mut self, name: &str, on: bool) {
        match name {
            "sound" => {
                self.state.settings.enable_sound = on;
                if on {
                    win::play_pin_sound(); // so you know what you get
                }
            }
            "notifications" => self.state.settings.show_notifications = on,
            "border" => {
                self.state.settings.show_border = on;
                self.update_borders();
            }
            "autostart" => {
                if !autostart::set_enabled(on) {
                    let text = self.tr(|t| t.invoke_autostart_failed());
                    self.toast(&text);
                }
                if let Some(ui) = self.ui() {
                    ui.set_autostart(autostart::is_enabled());
                }
                self.state.settings.asked_about_restart = true;
                self.refresh_restart_question();
            }
            _ => {}
        }
        self.save_now();
    }

    /// An index into `lang::CHOICES`, or -1 for the Windows language.
    fn choose_language(&mut self, i: i32) {
        let Some(ui) = self.ui() else { return };
        let choice = usize::try_from(i).ok().and_then(|i| lang::CHOICES.get(i));
        self.state.settings.language = choice.map(|c| c.0.to_string());
        apply_language(&ui, self.state.settings.language.as_deref());
        ui.set_language(i);
        self.save_now();
        // Texts that Rust filled in; the rest of the window follows by itself.
        self.refresh_shortcut_views();
        self.refresh_status();
    }

    fn update_borders(&self) {
        let targets: Vec<Hwnd> = match self.state.settings.show_border {
            true => self.pins.pinned().iter().map(|p| p.hwnd).collect(),
            false => Vec::new(),
        };
        border::set(&targets);
    }

    fn reenforce(&mut self) {
        let r = self.pins.reenforce();
        for &hwnd in &r.restored {
            flash::show(hwnd, flash::Kind::Pinned);
            flash::badge(hwnd, flash::Kind::Pinned, &self.tr(|t| t.invoke_pinned("".into())));
        }
        if r.list_changed {
            self.save_now();
            self.pins_changed();
        } else if r.titles_changed {
            self.save_soon();
            self.update_rows_in_place();
        }
    }

    fn save_now(&mut self) {
        self.save_timer.stop();
        self.state.pins = self.pins.saved();
        store::save(&self.state);
    }

    /// Opacity changes arrive in bursts while a slider is dragged: write the
    /// file once things settle.
    fn save_soon(&mut self) {
        let state_pins = self.pins.saved();
        let mut state = self.state.clone();
        state.pins = state_pins;
        self.save_timer.start(slint::TimerMode::SingleShot, Duration::from_millis(600), move || store::save(&state));
    }

    /// The pin list changed: update the rows, the borders, the timers and the
    /// tray.
    fn pins_changed(&mut self) {
        // The row under the pointer may be another one now, or gone.
        flash::end_hover();
        self.hide_tip();
        let mut keys: Vec<RowKey> = self.pins.pinned().iter().map(|p| RowKey::Live(p.hwnd)).collect();
        keys.extend((0..self.pins.pending().len()).map(RowKey::Waiting));
        let live: Vec<Hwnd> = self.pins.pinned().iter().map(|p| p.hwnd).collect();
        self.icons.retain(|h, _| live.contains(h));
        let new = live.iter().copied().filter(|h| !self.icons_asked.contains(h)).collect();
        self.icons_asked = live;
        self.fetch_icons(&self.pin_icons_job, new, App::pin_icon_arrived);

        // Take out and add single rows, so the others keep their place, their
        // keyboard focus and a slider being dragged.
        let mut i = 0;
        while i < self.rows.len() {
            if keys.contains(&self.rows[i]) {
                i += 1;
            } else {
                self.rows.remove(i);
                self.row_model.remove(i);
            }
        }
        for (i, &key) in keys.iter().enumerate() {
            if self.rows.get(i) != Some(&key) {
                self.rows.insert(i, key);
                self.row_model.insert(i, self.row_for(key));
            }
        }
        // Rows left behind by a change of order.
        while self.rows.len() > keys.len() {
            self.rows.pop();
            self.row_model.remove(self.rows.len());
        }
        self.update_rows_in_place();
        self.update_borders();
        self.refresh_restart_question();
        self.stay_in_front();
        self.look_again();

        let active = self.pins.is_active();
        host::watch_foreground(active);
        if active && !self.reenforce_timer.running() {
            let me = self.me.clone();
            self.reenforce_timer.start(slint::TimerMode::Repeated, Duration::from_secs(2), move || {
                if let Some(app) = me.upgrade() {
                    with(&app, |a| {
                        a.reenforce();
                        a.follow_foreground();
                    });
                }
            });
        } else if !active {
            self.reenforce_timer.stop();
        }
        self.refresh_status();
    }

    fn update_rows_in_place(&mut self) {
        for (i, key) in self.rows.clone().into_iter().enumerate() {
            let row = self.row_for(key);
            if self.row_model.row_data(i).as_ref() != Some(&row) {
                self.row_model.set_row_data(i, row);
            }
        }
    }

    fn row_for(&self, key: RowKey) -> PinRow {
        match key {
            RowKey::Live(hwnd) => {
                let p = self.pins.get(hwnd).expect("row for a pinned window");
                let app = if p.app.is_empty() { &p.process } else { &p.app };
                let (initial, tint) = initial_and_tint(app, &p.process);
                let icon = self.icons.get(&hwnd).cloned().flatten();
                PinRow {
                    title: p.title.as_str().into(),
                    app: app.as_str().into(),
                    opacity: p.opacity,
                    click_through: p.click_through,
                    has_icon: icon.is_some(),
                    icon: icon.unwrap_or_default(),
                    initial,
                    tint,
                    waiting: false,
                    unsure: false,
                }
            }
            RowKey::Waiting(i) => {
                let s = &self.pins.pending()[i];
                let app = if s.app.is_empty() { win::file_stem(&s.process_name) } else { s.app.clone() };
                let (initial, tint) = initial_and_tint(&app, &s.process_name);
                PinRow {
                    title: s.title.as_str().into(),
                    app: app.into(),
                    opacity: win::alpha_to_percent(s.opacity),
                    click_through: s.click_through,
                    icon: Image::default(),
                    has_icon: false,
                    initial,
                    tint,
                    waiting: true,
                    unsure: s.unsure,
                }
            }
        }
    }

    fn refresh_status(&self) {
        let count = self.pins.pinned().len() as i32;
        let tip = self.tr(|t| t.invoke_tray_tip(count));
        host::set_tray_tip(if tip.is_empty() { "PinIt" } else { &tip });
    }

    /// Everything in the window that shows a shortcut.
    fn refresh_shortcut_views(&self) {
        let Some(ui) = self.ui() else { return };
        let labels = |keys: &str| shortcuts::display_tokens(keys, win::key_label);
        let s = &self.state.settings.shortcuts;
        // Never tell anyone to press keys that another app has.
        let working = |action: usize, keys: &str| match self.hotkey_problems.contains(&action) {
            true => Vec::new(),
            false => labels(keys),
        };
        ui.set_pin_keys(key_model(working(0, &s.toggle_pin)));
        ui.set_fade_keys(key_model(working(2, &s.opacity_down)));
        ui.set_pin_keys_taken(self.hotkey_problems.contains(&0));
        ui.set_keys_taken(!self.hotkey_problems.is_empty());
        for (action, keys) in s.all().into_iter().enumerate() {
            let edit = ShortcutEdit {
                label: self.tr(|t| t.invoke_action(action as i32)),
                keys: key_model(labels(keys)),
                spoken: labels(keys).join(" ").into(),
                unavailable: self.hotkey_problems.contains(&action),
            };
            if action < self.edit_model.row_count() {
                self.edit_model.set_row_data(action, edit);
            } else {
                self.edit_model.push(edit);
            }
        }
    }

    // ---- Window picker ------------------------------------------------------

    /// `adopting`: choose the window a waiting pin belongs to.
    fn open_picker(&mut self, adopting: Option<usize>) {
        let Some(ui) = self.ui() else { return };
        ui.invoke_close_sheets();
        self.adopting = adopting;
        let waiting = adopting.and_then(|i| self.pins.pending().get(i)).cloned();
        ui.set_picking_for(waiting.as_ref().map(|s| s.title.as_str()).unwrap_or_default().into());
        let mut windows = win::enumerate_windows();
        if let Some(saved) = &waiting {
            // Pinned windows have their pin already; the same app goes first.
            windows.retain(|w| !self.pins.is_pinned(w.hwnd));
            windows.sort_by_key(|w| !w.process.eq_ignore_ascii_case(&saved.process_name));
        }
        self.picker = windows.into_iter().map(|w| (w, None)).collect();
        self.fetch_picker_icons();
        ui.set_pick_filter("".into());
        self.filter_picker();
        ui.set_picker_open(true);
        ui.invoke_focus_search();
    }

    fn fetch_picker_icons(&mut self) {
        self.picker_icons_job = Arc::default();
        let windows = self.picker.iter().map(|(w, _)| w.hwnd).collect();
        self.fetch_icons(&self.picker_icons_job, windows, App::picker_icon_arrived);
    }

    fn picker_icon_arrived(&mut self, hwnd: Hwnd, icon: Option<Image>) {
        let Some(i) = self.picker.iter().position(|(w, _)| w.hwnd == hwnd) else { return };
        self.picker[i].1 = icon;
        // Only this row, so the list keeps its place and its selection.
        if let Some(row) = self.picker_shown.iter().position(|&shown| shown == i) {
            self.pick_model.set_row_data(row, self.pick_item(i));
        }
    }

    fn filter_picker(&mut self) {
        let Some(ui) = self.ui() else { return };
        let filter = ui.get_pick_filter().to_lowercase();
        self.picker_shown = (0..self.picker.len())
            .filter(|&i| {
                let w = &self.picker[i].0;
                filter.is_empty() || w.title.to_lowercase().contains(&filter) || w.process.to_lowercase().contains(&filter)
                    || w.app.to_lowercase().contains(&filter)
            })
            .collect();
        let items: Vec<PickItem> = self.picker_shown.iter().map(|&i| self.pick_item(i)).collect();
        self.pick_model.set_vec(items);
        ui.invoke_first_pick();
    }

    fn pick_item(&self, i: usize) -> PickItem {
        let (w, icon) = &self.picker[i];
        let app = if w.app.is_empty() { &w.process } else { &w.app };
        let (initial, tint) = initial_and_tint(app, &w.process);
        PickItem {
            title: w.title.as_str().into(),
            app: app.as_str().into(),
            has_icon: icon.is_some(),
            icon: icon.clone().unwrap_or_default(),
            initial,
            tint,
            pinned: self.pins.is_pinned(w.hwnd),
        }
    }

    fn pick(&mut self, i: usize) {
        let Some(&index) = self.picker_shown.get(i) else { return };
        let hwnd = self.picker[index].0.hwnd;
        if let Some(ui) = self.ui() {
            ui.invoke_close_sheets();
        }
        let Some(waiting) = self.adopting.take() else {
            return self.toggle(hwnd, false);
        };
        let title = win::window_title(hwnd);
        match self.pins.adopt(waiting, hwnd) {
            Ok(()) => self.announce(hwnd, &title, None, false),
            Err(e) => self.explain(hwnd, &e),
        }
    }

    /// The answer to "Bring your pins back after a restart?".
    fn answer_restart(&mut self, yes: bool) {
        self.state.settings.asked_about_restart = true;
        if yes {
            self.change_setting("autostart", true); // says so if it fails
        }
        self.save_now();
        self.refresh_restart_question();
    }

    /// Pins only come back if PinIt is running, so ask once, as soon as there
    /// is something to bring back.
    fn refresh_restart_question(&self) {
        let Some(ui) = self.ui() else { return };
        let ask = !self.state.settings.asked_about_restart && !self.pins.pinned().is_empty() && !autostart::is_enabled();
        ui.set_ask_about_restart(ask);
    }

    fn choose_window(&mut self, i: usize) {
        if let Some(&RowKey::Waiting(p)) = self.rows.get(i) {
            self.open_picker(Some(p));
        }
    }

    // ---- Shortcut editor ----------------------------------------------------

    fn open_shortcut_editor(&mut self) {
        let Some(ui) = self.ui() else { return };
        self.register_shortcuts(); // so the "in use" marks are up to date
        ui.set_shortcut_error("".into());
        ui.set_shortcuts_open(true);
    }

    /// Put the saved shortcuts to work and show how that went.
    fn register_shortcuts(&mut self) {
        self.hotkey_problems = apply_shortcuts(&self.state.settings.shortcuts);
        self.refresh_shortcut_views();
    }

    fn start_recording(&mut self, action: usize) {
        let Some(ui) = self.ui() else { return };
        release_shortcuts();
        self.recording = Some(action);
        ui.set_shortcut_error("".into());
        ui.set_recorded_keys(key_model(Vec::new()));
        ui.set_recording(action as i32);
    }

    fn stop_recording(&mut self) {
        if self.recording.take().is_some() {
            if let Some(ui) = self.ui() {
                ui.set_recording(-1);
            }
            self.register_shortcuts();
        }
    }

    /// A key went down or up while recording.
    fn keys_pressed(&mut self) {
        let (Some(action), Some(ui)) = (self.recording, self.ui()) else { return };
        let (mods, key) = win::pressed_keys();
        ui.set_recorded_keys(key_model(shortcuts::modifier_labels(mods)));
        let Some(keys) = key.and_then(|vk| shortcuts::build(mods, vk)) else { return };
        if shortcuts::has_safe_modifier(mods) {
            self.change_shortcut(keys);
        } else {
            let tr = ui.global::<Tr>();
            ui.set_shortcut_error(tr.invoke_needs_modifier(tr.invoke_action(action as i32)));
        }
    }

    /// Give the action being recorded new keys ("" switches it off). They are
    /// kept only if Windows lets PinIt have them.
    fn change_shortcut(&mut self, keys: String) {
        let (Some(action), Some(ui)) = (self.recording, self.ui()) else { return };
        let current = &self.state.settings.shortcuts;
        let taken_by = current
            .all()
            .iter()
            .enumerate()
            .find(|&(i, other)| i != action && !keys.is_empty() && shortcuts::parse(other) == shortcuts::parse(&keys))
            .map(|(i, _)| i);
        if let Some(other) = taken_by {
            let tr = ui.global::<Tr>();
            ui.set_shortcut_error(tr.invoke_already_used(tr.invoke_action(other as i32)));
            return self.stop_recording();
        }
        let mut candidate = current.clone();
        *candidate.all_mut()[action] = keys.clone();
        if apply_shortcuts(&candidate).contains(&action) {
            let shown = shortcuts::display_tokens(&keys, win::key_label).join(" + ");
            ui.set_shortcut_error(ui.global::<Tr>().invoke_keys_taken(shown.into()));
        } else {
            self.state.settings.shortcuts = candidate;
            self.save_now();
            ui.set_shortcut_error("".into());
        }
        self.stop_recording();
    }

    fn restore_default_shortcuts(&mut self) {
        self.stop_recording();
        let extra = std::mem::take(&mut self.state.settings.shortcuts.extra);
        self.state.settings.shortcuts = store::Shortcuts { extra, ..Default::default() };
        self.save_now();
        self.register_shortcuts();
        if let Some(ui) = self.ui() {
            ui.set_shortcut_error("".into());
        }
    }
}
