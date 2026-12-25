//! store — PinIt's state in %LOCALAPPDATA%\PinIt\pinned.json.
//!
//! The same file and schema the Tauri and Qt builds use, so an existing
//! install's pins and settings carry straight over. Keys this build doesn't
//! know are kept and written back untouched.

use std::cell::Cell;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

fn yes() -> bool {
    true
}
fn opaque() -> i32 {
    255
}

/// Windows reuses window handles and process ids, but not together with the
/// moment the process started.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowId {
    pub handle: isize,
    pub process: u32,
    pub started: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedPin {
    #[serde(default)]
    pub process_name: String,
    #[serde(default)]
    pub title: String,
    /// The app's display name ("Notepad"), shown while the pin is waiting.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub app: String,
    /// 8-bit alpha (0-255), as the first Rust build wrote it.
    #[serde(default = "opaque")]
    pub opacity: i32,
    #[serde(default)]
    pub click_through: bool,
    // What the window looked like before PinIt first touched it, so re-pinning
    // after a crash doesn't mistake PinIt's own changes for the app's.
    // Default true = "unknown, trust the window", right for older files.
    #[serde(default = "yes")]
    pub was_layered: bool,
    #[serde(default = "yes")]
    pub was_topmost: bool,
    #[serde(default = "yes")]
    pub was_click_through: bool,
    /// The transparency the app itself had set: alpha, colour key, flags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_layering: Option<(u8, u32, u32)>,
    /// Exactly which window this is, for as long as its app runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowId>,
    /// Another window of the app that wasn't pinned had the same title, so
    /// app and title don't say which one this is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared_title: bool,
    /// A window matches, but it may be the wrong one: the user has to choose.
    #[serde(skip)]
    pub unsure: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl SavedPin {
    /// A saved pin belongs to a live window of the same app showing the same
    /// title. Matching on the app alone pinned whichever of its windows came
    /// first.
    pub fn matches(&self, process: &str, title: &str) -> bool {
        !self.title.is_empty() && title_key(&self.title) == title_key(title) && same_app(&self.process_name, process)
    }
}

/// Store apps are hosted by ApplicationFrameHost.exe. PinIt looks up the app
/// behind the frame, but can't while the app is suspended (and versions before
/// 3.1 never did), so the host's name stands for any app.
fn same_app(a: &str, b: &str) -> bool {
    const FRAME_HOST: &str = "ApplicationFrameHost.exe";
    a.eq_ignore_ascii_case(b) || a.eq_ignore_ascii_case(FRAME_HOST) || b.eq_ignore_ascii_case(FRAME_HOST)
}

/// The part of a title that names the document. Apps put short-lived marks in
/// front of it: "*Untitled - Notepad" and "● main.rs" have unsaved changes,
/// "(3) Inbox" has three unread messages. A pin saved with such a mark must
/// still find its window once the mark is gone.
pub fn title_key(title: &str) -> &str {
    let mut t = title.trim();
    loop {
        let mut rest = t.trim_start_matches(['*', '●', '•', '◦']).trim_start();
        if let Some((count, after)) = rest.strip_prefix('(').and_then(|r| r.split_once(')'))
            && !count.is_empty()
            && count.chars().all(|c| c.is_ascii_digit() || c == '+')
        {
            rest = after.trim_start();
        }
        if rest.is_empty() {
            return t; // nothing but marks: they are the title
        }
        if rest == t {
            return t;
        }
        t = rest;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    pub toggle_pin: String,
    pub opacity_up: String,
    pub opacity_down: String,
    pub toggle_window: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Shortcuts {
            toggle_pin: "super+ctrl+KeyT".into(),
            opacity_up: "super+ctrl+Equal".into(),
            opacity_down: "super+ctrl+Minus".into(),
            toggle_window: "super+ctrl+KeyP".into(),
            extra: Map::new(),
        }
    }
}

impl Shortcuts {
    /// The keys of every action: pin, opacity up, opacity down, show window.
    pub fn all(&self) -> [&String; 4] {
        [&self.toggle_pin, &self.opacity_up, &self.opacity_down, &self.toggle_window]
    }

    pub fn all_mut(&mut self) -> [&mut String; 4] {
        [&mut self.toggle_pin, &mut self.opacity_up, &mut self.opacity_down, &mut self.toggle_window]
    }
}

/// Where the PinIt window was: position in physical pixels, size in logical.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enable_sound: bool,
    pub show_notifications: bool,
    /// Keep a thin border around every pinned window.
    pub show_border: bool,
    /// "en", "zh_CN"...; none follows the Windows display language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<Placement>,
    pub has_seen_tray_notice: bool,
    pub start_with_windows: bool,
    /// The user has answered whether pins should come back after a restart.
    pub asked_about_restart: bool,
    pub shortcuts: Shortcuts,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enable_sound: true,
            show_notifications: false,
            show_border: true,
            language: None,
            window: None,
            has_seen_tray_notice: false,
            start_with_windows: false,
            asked_about_restart: false,
            shortcuts: Shortcuts::default(),
            extra: Map::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// An object keyed "<process>:<index>" — the schema the Tauri build chose.
    #[serde(with = "pin_map")]
    pub pins: Vec<SavedPin>,
    pub settings: Settings,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `pins` is a JSON object keyed "<process>:<index>"; the index after the last
/// colon keeps the pin order.
mod pin_map {
    use super::SavedPin;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde_json::{Map, Value};

    pub fn serialize<S: Serializer>(pins: &[SavedPin], s: S) -> Result<S::Ok, S::Error> {
        let mut map = Map::new();
        for (i, pin) in pins.iter().enumerate() {
            let value = serde_json::to_value(pin).map_err(serde::ser::Error::custom)?;
            map.insert(format!("{}:{i}", pin.process_name), value);
        }
        map.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<SavedPin>, D::Error> {
        // An unreadable pin is an error, so that `parse` hears of it.
        in_order(Map::deserialize(d)?, serde_json::from_value).map_err(serde::de::Error::custom)
    }

    /// The pins in `map`, each made by `read`. Without an app a pin can't be
    /// matched to any window.
    pub fn in_order<E>(
        map: Map<String, Value>,
        read: impl Fn(Value) -> Result<SavedPin, E>,
    ) -> Result<Vec<SavedPin>, E> {
        let index = |key: &str| key.rsplit(':').next().and_then(|n| n.parse().ok()).unwrap_or(u64::MAX);
        let mut entries = Vec::new();
        for (key, value) in map {
            entries.push((index(&key), read(value)?));
        }
        entries.retain(|(_, pin)| !pin.process_name.is_empty());
        entries.sort_by_key(|(k, _)| *k);
        Ok(entries.into_iter().map(|(_, p)| p).collect())
    }
}

/// %LOCALAPPDATA%\PinIt — pinned.json and pinit.log. (PinIt-dev for a
/// development build, so it never touches an installed copy's pins.)
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(format!("PinIt{}", crate::instance_suffix()))
}

thread_local! {
    /// pinned.json is there but could not be read. The user's pins are still
    /// in it, so `save` must not replace it.
    static UNREAD: Cell<bool> = const { Cell::new(false) };
}

/// None while pinned.json can't be read. Nothing is saved until `try_load`
/// has read it.
pub fn load() -> Option<State> {
    load_from(&data_dir())
}

pub fn try_load() -> Result<State, Error> {
    read(&data_dir())
}

fn load_from(dir: &Path) -> Option<State> {
    // At login a virus scanner or a backup tool can hold the file for a
    // moment, so try for a little while.
    let mut state = read(dir);
    for _ in 0..10 {
        if state.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        state = read(dir);
    }
    let error = match state {
        Ok(state) => return Some(state),
        Err(e) => e,
    };
    // Another program lets go of the file sooner or later. Any other error is
    // likely to stay: put the file aside, so that settings can be saved again.
    let in_use = matches!(error.raw_os_error(), Some(32 | 33)); // sharing or lock violation
    if !in_use && std::fs::rename(dir.join("pinned.json"), dir.join("pinned.json.unread")).is_ok() {
        crate::logfile::warning!("Could not read pinned.json ({error}); it is now pinned.json.unread");
        UNREAD.set(false);
        return Some(State::default());
    }
    crate::logfile::warning!("Could not read pinned.json ({error}); nothing is saved until that works");
    None
}

fn read(dir: &Path) -> Result<State, Error> {
    let path = dir.join("pinned.json");
    let bytes = std::fs::read(&path).or_else(|e| match e.kind() {
        ErrorKind::NotFound => Ok(b"{}".to_vec()),
        _ => Err(e),
    });
    UNREAD.set(bytes.is_err());
    let (state, damaged) = parse(&bytes?);
    if let Some(why) = damaged {
        // Keep the broken file for a look later: the next save would
        // otherwise overwrite whatever could still be recovered from it.
        crate::logfile::warning!("pinned.json is damaged ({why}); a copy is in pinned.json.corrupt");
        let _ = std::fs::copy(&path, dir.join("pinned.json.corrupt"));
    }
    Ok(state)
}

/// Read as much of the file as makes sense, and say what was wrong with the
/// rest: one bad value must not cost the user their pins or settings.
fn parse(bytes: &[u8]) -> (State, Option<String>) {
    // Editors such as older Notepads save UTF-8 with a byte order mark.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let error = match serde_json::from_slice(bytes) {
        Ok(state) => return (state, None),
        Err(e) => e.to_string(),
    };
    let mut state = State::default();
    if let Ok(Value::Object(mut map)) = serde_json::from_slice(bytes) {
        if let Some(Value::Object(pins)) = map.remove("pins") {
            state.pins = pin_map::in_order(pins, what_fits).unwrap_or_default();
        }
        if let Some(settings) = map.remove("settings") {
            state.settings = what_fits(settings).unwrap_or_default();
        }
        state.extra = map;
    }
    (state, Some(error))
}

/// A `T` made of the values in a JSON object, leaving out those that don't fit.
fn what_fits<T: DeserializeOwned>(object: Value) -> serde_json::Result<T> {
    let mut good = Map::new();
    if let Value::Object(map) = object {
        for (key, value) in map {
            let mut attempt = good.clone();
            attempt.insert(key, value);
            if serde_json::from_value::<T>(Value::Object(attempt.clone())).is_ok() {
                good = attempt;
            }
        }
    }
    serde_json::from_value(Value::Object(good))
}

pub fn save(state: &State) {
    save_to(&data_dir(), state);
}

/// Write via a temporary file and rename, so a crash or power cut mid-write
/// can't leave a half-written pinned.json.
fn save_to(dir: &Path, state: &State) {
    use std::io::Write;
    if UNREAD.get() {
        return;
    }
    let file = dir.join("pinned.json");
    let _ = std::fs::create_dir_all(dir);
    let Ok(json) = serde_json::to_vec_pretty(state) else { return };
    if std::fs::read(&file).is_ok_and(|old| old == json) {
        return;
    }
    let tmp = dir.join("pinned.json.tmp");
    let written = std::fs::File::create(&tmp)
        .and_then(|mut f| {
            f.write_all(&json)?;
            f.sync_all() // on disk before the rename makes it the real one
        })
        .and_then(|()| std::fs::rename(&tmp, &file));
    if let Err(e) = written {
        crate::logfile::warning!("Could not save {}: {e}", file.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_qt_and_tauri_schema() {
        let json = r#"{
            "pins": {
                "b.exe:1": {"process_name": "b.exe", "title": "B", "opacity": 128},
                "a.exe:0": {"process_name": "a.exe", "title": "A", "opacity": 255,
                      "click_through": true, "was_layered": false, "future_key": 7}
            },
            "settings": {"enable_sound": false, "shortcuts": {"toggle_pin": "alt+KeyQ"}}
        }"#;
        let state: State = serde_json::from_str(json).unwrap();
        assert_eq!(state.pins.len(), 2);
        assert_eq!(state.pins[0].title, "A");
        assert!(state.pins[0].click_through);
        assert!(!state.pins[0].was_layered);
        assert!(state.pins[1].was_layered, "missing flags default to true");
        assert!(!state.settings.enable_sound);
        assert_eq!(state.settings.shortcuts.toggle_pin, "alt+KeyQ");
        assert_eq!(state.settings.shortcuts.toggle_window, "super+ctrl+KeyP");

        // Unknown keys survive a round trip.
        let again: State = serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
        assert_eq!(again, state);
        assert_eq!(again.pins[0].extra["future_key"], 7);
    }

    #[test]
    fn empty_or_broken_files_give_defaults() {
        let state: State = serde_json::from_str("{}").unwrap();
        assert!(state.pins.is_empty());
        assert!(state.settings.enable_sound);
        assert!(serde_json::from_str::<State>("not json").is_err());
    }

    #[test]
    fn matching_needs_app_and_title() {
        let pin: SavedPin = serde_json::from_str(r#"{"process_name":"Code.exe","title":"x"}"#).unwrap();
        assert!(pin.matches("code.exe", "x"));
        assert!(!pin.matches("code.exe", "y"));
        assert!(!pin.matches("other.exe", "x"));
    }

    #[test]
    fn short_lived_title_marks_do_not_matter() {
        assert_eq!(title_key("*Untitled - Notepad"), "Untitled - Notepad");
        assert_eq!(title_key("● main.rs - Code"), "main.rs - Code");
        assert_eq!(title_key("(3) Inbox"), "Inbox");
        assert_eq!(title_key("(12+) * Chat"), "Chat");
        // Not marks: these are part of the name.
        assert_eq!(title_key("(draft) Plan"), "(draft) Plan");
        assert_eq!(title_key("***"), "***");
        assert_eq!(title_key("(1)"), "(1)");
        let pin: SavedPin = serde_json::from_str(r#"{"process_name":"notepad.exe","title":"*a - Notepad"}"#).unwrap();
        assert!(pin.matches("notepad.exe", "a - Notepad"));
        assert!(!pin.matches("notepad.exe", "b - Notepad"));
    }

    #[test]
    fn store_apps_match_through_their_frame_host() {
        let old: SavedPin =
            serde_json::from_str(r#"{"process_name":"ApplicationFrameHost.exe","title":"Calculator"}"#).unwrap();
        assert!(old.matches("CalculatorApp.exe", "Calculator"));
        assert!(!old.matches("CalculatorApp.exe", "Clock"));
    }

    #[test]
    fn a_window_is_remembered_exactly() {
        let mut pin: SavedPin = serde_json::from_str(r#"{"process_name":"a.exe","title":"A"}"#).unwrap();
        assert!(pin.window.is_none() && !pin.shared_title, "files from before 3.1");
        pin.window = Some(WindowId { handle: 0x1234, process: 42, started: u64::MAX });
        pin.own_layering = Some((204, 0, 2));
        pin.shared_title = true;
        let again: SavedPin = serde_json::from_value(serde_json::to_value(&pin).unwrap()).unwrap();
        assert_eq!(again, pin);
    }

    #[test]
    fn one_bad_value_does_not_cost_the_rest() {
        let json = r#"{"pins": {"a.exe:0": {"process_name": "a.exe", "title": "A"}, "b.exe:1": 5},
                       "settings": {"enable_sound": "loud", "show_notifications": true}}"#;
        let (state, damaged) = parse(json.as_bytes());
        assert!(damaged.is_some());
        assert_eq!(state.pins.len(), 1);
        assert!(state.settings.show_notifications);
        assert!(state.settings.enable_sound, "the unreadable setting falls back to its default");

        let (state, damaged) = parse(b"half a fi");
        assert!(damaged.is_some() && state.pins.is_empty());
        let (_, damaged) = parse(b"\xef\xbb\xbf{}");
        assert!(damaged.is_none());
    }

    #[test]
    fn a_bad_pin_is_repaired_and_reported() {
        let json = r#"{"pins": {
            "a.exe:0": {"process_name": "a.exe", "title": "A", "opacity": "half", "click_through": true},
            "b.exe:1": 5,
            "c.exe:2": {"process_name": "c.exe", "title": "C"}}}"#;
        let (state, damaged) = parse(json.as_bytes());
        assert!(damaged.is_some(), "otherwise there is no copy of the file");
        let titles: Vec<&str> = state.pins.iter().map(|p| p.title.as_str()).collect();
        assert_eq!(titles, ["A", "C"]);
        assert!(state.pins[0].click_through);
        assert_eq!(state.pins[0].opacity, 255, "the unreadable value falls back to its default");
    }

    #[test]
    fn a_file_in_use_is_never_replaced() {
        use std::os::windows::fs::OpenOptionsExt;
        let json = r#"{"pins": {"a.exe:0": {"process_name": "a.exe", "title": "A"}}}"#;
        let dir = std::env::temp_dir().join(format!("pinit-store-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("pinned.json"), json).unwrap();
        let lock = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join("pinned.json")).unwrap();
        assert!(load_from(&dir).is_none());
        drop(lock);
        save_to(&dir, &State::default());
        assert_eq!(std::fs::read_to_string(dir.join("pinned.json")).unwrap(), json);

        // Once it has been read, saving works again.
        assert_eq!(read(&dir).unwrap().pins.len(), 1);
        save_to(&dir, &State::default());
        assert!(read(&dir).unwrap().pins.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
