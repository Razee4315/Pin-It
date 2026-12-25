//! win — the Win32 calls PinIt makes on other apps' windows.
//!
//! Everything that touches a foreign HWND lives here, so the rest of the app
//! deals in plain `Hwnd` values and never needs `unsafe`.

use std::mem::size_of;

use windows::Win32::Foundation::{CloseHandle, COLORREF, FILETIME, HWND, LPARAM, RECT, TRUE, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_CLOAKED,
    DWMWA_EXTENDED_FRAME_BOUNDS, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetMonitorInfoW, GetObjectW, MonitorFromPoint, MonitorFromWindow,
    SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTONULL,
};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{w, BOOL, HSTRING, PCWSTR, PWSTR};

/// A window handle as a plain number, so it can be stored, compared, hashed
/// and sent across threads.
pub type Hwnd = isize;

pub const MIN_OPACITY: i32 = 20;
pub const MAX_OPACITY: i32 = 100;

fn h(hwnd: Hwnd) -> HWND {
    HWND(hwnd as *mut _)
}

pub fn percent_to_alpha(percent: i32) -> u8 {
    let p = percent.clamp(0, 100);
    ((p * 255 + 50) / 100) as u8
}

pub fn alpha_to_percent(alpha: i32) -> i32 {
    let a = alpha.clamp(0, 255);
    (a * 100 + 127) / 255
}

pub fn window_title(hwnd: Hwnd) -> String {
    unsafe {
        let len = GetWindowTextLengthW(h(hwnd));
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = GetWindowTextW(h(hwnd), &mut buf);
        String::from_utf16_lossy(&buf[..copied.max(0) as usize])
    }
}

pub fn process_id(hwnd: Hwnd) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(h(hwnd), Some(&mut pid)) };
    pid
}

/// Which window this is, in a form that stays unique until Windows restarts
/// and beyond. None if the process can't be asked.
pub fn identity(hwnd: Hwnd) -> Option<crate::store::WindowId> {
    let process = process_id(hwnd);
    if process == 0 {
        return None;
    }
    let mut created = FILETIME::default();
    let (mut exited, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let known = GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user);
        let _ = CloseHandle(handle);
        known.ok()?;
    }
    let started = (created.dwHighDateTime as u64) << 32 | created.dwLowDateTime as u64;
    Some(crate::store::WindowId { handle: hwnd, process, started })
}

/// Full path of the exe behind the window. A Store app's window belongs to
/// ApplicationFrameHost.exe; the app itself owns the CoreWindow inside it.
pub fn process_path(hwnd: Hwnd) -> String {
    let mut pid = process_id(hwnd);
    if class_name(hwnd) == "ApplicationFrameWindow"
        && let Ok(core) = unsafe { FindWindowExW(Some(h(hwnd)), None, w!("Windows.UI.Core.CoreWindow"), None) }
    {
        pid = process_id(core.0 as Hwnd);
    }
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let Ok(proc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut size);
        let _ = CloseHandle(proc);
        if ok.is_err() {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..size as usize])
    }
}

/// "notepad.exe" from its full path.
pub fn file_name(path: &str) -> String {
    path.rsplit('\\').next().unwrap_or(path).to_string()
}

/// "notepad.exe" — the file name of the process that owns the window.
pub fn process_name(hwnd: Hwnd) -> String {
    file_name(&process_path(hwnd))
}

/// What people call the app: "Google Chrome", not "chrome.exe". This is the
/// description in the exe's properties, or the file name without ".exe".
pub fn app_name(path: &str) -> String {
    thread_local! {
        static NAMES: std::cell::RefCell<std::collections::HashMap<String, String>> = Default::default();
    }
    if path.is_empty() {
        return String::new();
    }
    if let Some(name) = NAMES.with(|n| n.borrow().get(path).cloned()) {
        return name;
    }
    let name = file_description(path).unwrap_or_else(|| file_stem(&file_name(path)));
    NAMES.with(|n| n.borrow_mut().insert(path.to_string(), name.clone()));
    name
}

/// "notepad" from "notepad.exe".
pub fn file_stem(file: &str) -> String {
    match file.len().checked_sub(4).and_then(|i| file.split_at_checked(i)) {
        Some((stem, ext)) if ext.eq_ignore_ascii_case(".exe") && !stem.is_empty() => stem.to_string(),
        _ => file.to_string(),
    }
}

fn file_description(path: &str) -> Option<String> {
    let file = HSTRING::from(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(&file, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&file, None, size, data.as_mut_ptr() as *mut _).ok()?;
        let query = |key: &str| -> Option<(*const u16, usize)> {
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            let found = VerQueryValueW(data.as_ptr() as *const _, &HSTRING::from(key), &mut ptr, &mut len).as_bool();
            (found && !ptr.is_null() && len > 0).then_some((ptr as *const u16, len as usize))
        };
        // The first language the file lists: a language and a code page. The
        // length of this one is in bytes, that of a string in characters.
        let (lang, bytes) = query("\\VarFileInfo\\Translation")?;
        if bytes < 4 {
            return None;
        }
        let (language, codepage) = (lang.read_unaligned(), lang.add(1).read_unaligned());
        let (text, len) = query(&format!("\\StringFileInfo\\{language:04x}{codepage:04x}\\FileDescription"))?;
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
        let text = text.trim_end_matches('\0').trim();
        // Some programs put a whole sentence there.
        (!text.is_empty() && text.chars().count() <= 40).then(|| text.to_string())
    }
}

/// A window whose app has stopped answering. Changing such a window waits for
/// the app, so PinIt would freeze along with it.
pub fn is_hung(hwnd: Hwnd) -> bool {
    unsafe { IsHungAppWindow(h(hwnd)).as_bool() }
}

pub fn foreground_window() -> Hwnd {
    unsafe { GetForegroundWindow().0 as Hwnd }
}

pub fn is_valid_window(hwnd: Hwnd) -> bool {
    hwnd != 0 && unsafe { IsWindow(Some(h(hwnd))).as_bool() }
}

fn ex_style(hwnd: Hwnd) -> u32 {
    unsafe { GetWindowLongW(h(hwnd), GWL_EXSTYLE) as u32 }
}

fn set_ex_style(hwnd: Hwnd, style: u32) {
    unsafe {
        SetWindowLongW(h(hwnd), GWL_EXSTYLE, style as i32);
    }
}

pub fn is_topmost(hwnd: Hwnd) -> bool {
    ex_style(hwnd) & WS_EX_TOPMOST.0 != 0
}

pub fn is_layered(hwnd: Hwnd) -> bool {
    ex_style(hwnd) & WS_EX_LAYERED.0 != 0
}

pub fn is_click_through(hwnd: Hwnd) -> bool {
    ex_style(hwnd) & WS_EX_TRANSPARENT.0 != 0
}

pub fn class_name(hwnd: Hwnd) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(h(hwnd), &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

/// The window's visible frame in physical pixels (without the invisible
/// resize borders Windows 10/11 add around it).
pub fn frame_rect(hwnd: Hwnd) -> Option<RECT> {
    unsafe {
        let mut r = RECT::default();
        let dwm = DwmGetWindowAttribute(
            h(hwnd),
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            size_of::<RECT>() as u32,
        );
        if dwm.is_err() && GetWindowRect(h(hwnd), &mut r).is_err() {
            return None;
        }
        (r.right > r.left && r.bottom > r.top).then_some(r)
    }
}

/// Parts of the Windows shell that must never be pinned.
pub fn is_shell_class(class: &str) -> bool {
    const SHELL_CLASSES: &[&str] = &[
        "Progman",                             // desktop
        "WorkerW",                             // desktop (wallpaper host)
        "Shell_TrayWnd",                       // taskbar
        "Shell_SecondaryTrayWnd",              // taskbar on other monitors
        "NotifyIconOverflowWindow",            // tray overflow (Windows 10)
        "TopLevelWindowForOverflowXamlIsland", // tray overflow (Windows 11)
        "Windows.UI.Core.CoreWindow",          // Start, Search, Action Center
        "XamlExplorerHostIslandWindow",        // Task View / Alt+Tab (Windows 11)
        "MultitaskingViewFrame",               // Task View / Alt+Tab (Windows 10)
        "TaskListThumbnailWnd",                // taskbar thumbnails
        "ForegroundStaging",                   // shell focus hand-off helper
    ];
    SHELL_CLASSES.contains(&class)
}

pub fn is_pinnable(hwnd: Hwnd) -> bool {
    if !is_valid_window(hwnd) {
        return false;
    }
    if process_id(hwnd) == unsafe { GetCurrentProcessId() } {
        return false; // PinIt's own windows
    }
    !is_shell_class(&class_name(hwnd))
}

pub fn apply_topmost(hwnd: Hwnd) -> bool {
    unsafe {
        SetWindowPos(h(hwnd), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
            .is_ok()
    }
}

/// Take the window out of the always-on-top group. It keeps its place in front
/// of the ordinary windows.
pub fn remove_topmost(hwnd: Hwnd) -> bool {
    let mut flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    if is_hung(hwnd) {
        flags |= SWP_ASYNCWINDOWPOS; // done whenever the app answers again
    }
    unsafe { SetWindowPos(h(hwnd), Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags).is_ok() }
}

/// How a window that sets its own transparency was drawn, so it can be put
/// back exactly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layering {
    alpha: u8,
    color_key: COLORREF,
    flags: LAYERED_WINDOW_ATTRIBUTES_FLAGS,
}

impl Layering {
    pub fn to_saved(self) -> (u8, u32, u32) {
        (self.alpha, self.color_key.0, self.flags.0)
    }

    pub fn from_saved((alpha, key, flags): (u8, u32, u32)) -> Self {
        Layering { alpha, color_key: COLORREF(key), flags: LAYERED_WINDOW_ATTRIBUTES_FLAGS(flags) }
    }

    pub fn opacity_percent(&self) -> Option<i32> {
        self.flags.contains(LWA_ALPHA).then(|| alpha_to_percent(self.alpha as i32))
    }
}

pub fn layering(hwnd: Hwnd) -> Option<Layering> {
    let (mut alpha, mut color_key, mut flags) = (255u8, COLORREF(0), LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    unsafe { GetLayeredWindowAttributes(h(hwnd), Some(&mut color_key), Some(&mut alpha), Some(&mut flags)) }.ok()?;
    Some(Layering { alpha, color_key, flags })
}

/// `original`: how the app itself had set the window up, if it had. A colour
/// the app draws as see-through stays that way while PinIt fades the rest.
/// Fails for windows that paint their own transparency.
pub fn set_opacity_percent(hwnd: Hwnd, percent: i32, original: Option<Layering>) -> bool {
    let percent = percent.clamp(MIN_OPACITY, MAX_OPACITY);
    let ex = ex_style(hwnd);
    if ex & WS_EX_LAYERED.0 == 0 {
        set_ex_style(hwnd, ex | WS_EX_LAYERED.0);
    }
    let (key, keyed) = match original {
        Some(o) if o.flags.contains(LWA_COLORKEY) => (o.color_key, LWA_COLORKEY),
        _ => (COLORREF(0), LAYERED_WINDOW_ATTRIBUTES_FLAGS(0)),
    };
    unsafe { SetLayeredWindowAttributes(h(hwnd), key, percent_to_alpha(percent), LWA_ALPHA | keyed).is_ok() }
}

pub fn set_click_through(hwnd: Hwnd, enabled: bool) -> bool {
    let ex = ex_style(hwnd);
    let wanted = if enabled { ex | WS_EX_TRANSPARENT.0 } else { ex & !WS_EX_TRANSPARENT.0 };
    if wanted != ex {
        set_ex_style(hwnd, wanted);
    }
    is_click_through(hwnd) == enabled
}

/// Undo `set_opacity_percent`. `keep_layered`: the window was layered before
/// PinIt touched it (it manages its own transparency), so leave its style and
/// put `original` back.
pub fn restore_opacity(hwnd: Hwnd, keep_layered: bool, original: Option<Layering>) {
    unsafe {
        if keep_layered {
            let o = original.unwrap_or(Layering { alpha: 255, color_key: COLORREF(0), flags: LWA_ALPHA });
            let _ = SetLayeredWindowAttributes(h(hwnd), o.color_key, o.alpha, o.flags);
            return;
        }
        let _ = SetLayeredWindowAttributes(h(hwnd), COLORREF(0), 255, LWA_ALPHA);
        let ex = ex_style(hwnd);
        if ex & WS_EX_LAYERED.0 != 0 && !is_hung(hwnd) {
            set_ex_style(hwnd, ex & !WS_EX_LAYERED.0);
            let _ = SetWindowPos(
                h(hwnd),
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

pub fn is_minimized(hwnd: Hwnd) -> bool {
    unsafe { IsIconic(h(hwnd)).as_bool() }
}

/// One of PinIt's own windows.
pub fn is_own(hwnd: Hwnd) -> bool {
    process_id(hwnd) == unsafe { GetCurrentProcessId() }
}

/// Bring another app's window to the front, un-minimizing it if needed.
pub fn activate(hwnd: Hwnd) {
    unsafe {
        if IsIconic(h(hwnd)).as_bool() {
            let _ = ShowWindowAsync(h(hwnd), SW_RESTORE);
        }
        let _ = SetForegroundWindow(h(hwnd));
    }
}

pub struct WindowInfo {
    pub hwnd: Hwnd,
    pub title: String,
    pub process: String,
    pub app: String,
}

/// Handle and title of every window that could be pinned, front to back.
/// Cheap enough to ask every few seconds: no other app has to answer.
pub fn titled_windows() -> Vec<(Hwnd, String)> {
    top_level_windows(|hwnd| is_shown(hwnd) && ex_style(hwnd) & WS_EX_TOOLWINDOW.0 == 0)
        .into_iter()
        .filter(|&hwnd| is_pinnable(hwnd))
        .map(|hwnd| (hwnd, window_title(hwnd)))
        .filter(|(_, title)| !title.is_empty())
        .collect()
}

/// Real application windows, front to back: visible, not cloaked, not tool
/// windows, not the shell, not PinIt.
pub fn enumerate_windows() -> Vec<WindowInfo> {
    titled_windows()
        .into_iter()
        .map(|(hwnd, title)| {
            let path = process_path(hwnd);
            WindowInfo { hwnd, title, process: file_name(&path), app: app_name(&path) }
        })
        .collect()
}

/// Every top-level window that passes `keep`, front to back.
fn top_level_windows(keep: impl Fn(Hwnd) -> bool) -> Vec<Hwnd> {
    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe { (*(lparam.0 as *mut Vec<Hwnd>)).push(hwnd.0 as Hwnd) };
        TRUE
    }
    let mut all: Vec<Hwnd> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut all as *mut _ as isize));
    }
    all.retain(|&hwnd| keep(hwnd));
    all
}

/// Visible, and not cloaked (suspended Store apps and windows on another
/// virtual desktop are "visible" but not drawn).
pub fn is_shown(hwnd: Hwnd) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        // Most top-level windows are hidden, and asking the compositor is slow:
        // ask it only about the visible ones.
        if !IsWindowVisible(h(hwnd)).as_bool() {
            return false;
        }
        let _ = DwmGetWindowAttribute(
            h(hwnd),
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            size_of::<u32>() as u32,
        );
        cloaked == 0
    }
}

/// Whether nothing but always-on-top windows is in front of `ours`.
pub fn is_in_front(ours: Hwnd) -> bool {
    top_level_windows(|hwnd| {
        hwnd == ours
            || (is_shown(hwnd)
                && ex_style(hwnd) & (WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0) == 0
                && !unsafe { IsIconic(h(hwnd)).as_bool() }
                && is_pinnable(hwnd))
    })
    .first()
        == Some(&ours)
}

/// Run `work` with COM set up on this thread. The shell needs it to look up an
/// exe's icon.
pub fn with_com(work: impl FnOnce()) {
    unsafe {
        let ready = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        work();
        if ready {
            CoUninitialize();
        }
    }
}

/// The icon a window shows in its title bar / the taskbar, as premultiplied
/// RGBA pixels, `size` x `size`. None if the window has no icon. Not for the
/// UI thread: a busy app takes a while to answer, and so can the shell.
pub fn window_icon_rgba(hwnd: Hwnd, size: u32) -> Option<Vec<u8>> {
    const TIMEOUT_MS: u32 = 100;
    unsafe {
        let mut icon: usize = 0;
        // Ask the window first, then its class. The big icon (32 px) stays
        // sharp at any display scale; the small one is 16 px.
        for which in [ICON_BIG, ICON_SMALL2, ICON_SMALL] {
            let mut result = 0usize;
            let ok = SendMessageTimeoutW(
                h(hwnd),
                WM_GETICON,
                WPARAM(which as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                TIMEOUT_MS,
                Some(&mut result),
            );
            if ok.0 == 0 {
                break; // busy or hung: don't wait for it again
            }
            if result != 0 {
                icon = result;
                break;
            }
        }
        if icon == 0 {
            icon = GetClassLongPtrW(h(hwnd), GCLP_HICON);
        }
        if icon == 0 {
            icon = GetClassLongPtrW(h(hwnd), GCLP_HICONSM);
        }
        if icon == 0 && class_name(hwnd) == "ApplicationFrameWindow" {
            return None; // a Store app: its exe only has a blank icon
        }
        if icon == 0 {
            return file_icon_rgba(&process_path(hwnd), size);
        }
        // The icon belongs to the other app: draw it, never destroy it.
        icon_to_rgba(HICON(icon as *mut _), size)
    }
}

/// The icon File Explorer shows for the exe.
fn file_icon_rgba(path: &str, size: u32) -> Option<Vec<u8>> {
    if path.is_empty() {
        return None;
    }
    // The shell finds no icon at times when two threads ask at once.
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut info = SHFILEINFOW::default();
    unsafe {
        let found = SHGetFileInfoW(
            &HSTRING::from(path),
            Default::default(),
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if found == 0 || info.hIcon.is_invalid() {
            return None;
        }
        let pixels = icon_to_rgba(info.hIcon, size);
        let _ = DestroyIcon(info.hIcon); // this one is ours
        pixels
    }
}

/// How many pixels an icon was drawn with.
unsafe fn icon_size(icon: HICON) -> Option<u32> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(icon, &mut info).ok()?;
        let mut bitmap = BITMAP::default();
        // Black and white icons have only the mask; it is as wide as the icon.
        let from = if info.hbmColor.is_invalid() { info.hbmMask } else { info.hbmColor };
        let got = GetObjectW(from.into(), size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut _));
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
        (got != 0 && (1..=256).contains(&bitmap.bmWidth)).then_some(bitmap.bmWidth as u32)
    }
}

/// The icon's own pixels, resized to `wanted`. Windows would resize it while
/// drawing, but roughly.
unsafe fn icon_to_rgba(icon: HICON, wanted: u32) -> Option<Vec<u8>> {
    unsafe {
        let size = icon_size(icon).unwrap_or(wanted);
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return None;
        }
        let draw = |flags: DI_FLAGS, fill: u8| -> Option<Vec<u8>> {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size as i32,
                    biHeight: -(size as i32), // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            let len = (size * size * 4) as usize;
            std::ptr::write_bytes(bits as *mut u8, fill, len);
            let old = SelectObject(dc, bmp.into());
            let drawn = DrawIconEx(dc, 0, 0, icon, size as i32, size as i32, 0, None, flags);
            SelectObject(dc, old);
            let pixels = std::slice::from_raw_parts(bits as *const u8, len).to_vec();
            let _ = DeleteObject(bmp.into());
            drawn.ok()?;
            Some(pixels)
        };

        let result = (|| {
            let mut bgra = draw(DI_NORMAL, 0)?;
            // Old-style icons carry no alpha channel: take opacity from the mask
            // (drawn black where the icon is opaque).
            if bgra.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
                let mask = draw(DI_MASK, 0xff)?;
                for (px, m) in bgra.as_chunks_mut::<4>().0.iter_mut().zip(mask.as_chunks::<4>().0) {
                    px[3] = if m[0] == 0 { 255 } else { 0 };
                    if px[3] == 0 {
                        px[0] = 0;
                        px[1] = 0;
                        px[2] = 0;
                    }
                }
            }
            for px in bgra.as_chunks_mut::<4>().0 {
                px.swap(0, 2); // BGRA -> RGBA
            }
            Some(crate::scale::resize(&bgra, size, wanted))
        })();
        let _ = DeleteDC(dc);
        result
    }
}

/// Whether the user has Windows animations switched on (Settings >
/// Accessibility > Visual effects).
pub fn animations_enabled() -> bool {
    let mut enabled: BOOL = TRUE;
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    enabled.as_bool()
}

/// A soft bundled "tick" rather than the system ding. SND_ASYNC reads the
/// buffer after this returns, which a `'static` slice allows.
pub fn play_pin_sound() {
    static TICK: &[u8] = include_bytes!("../../resources/tick.wav");
    unsafe {
        let _ = PlaySoundW(PCWSTR(TICK.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}

/// Make PinIt's own title bar match its theme: dark caption buttons in dark
/// mode, and (Windows 11) the caption painted in the window's own colour.
pub fn style_title_bar(hwnd: Hwnd, dark: bool, caption_rgb: u32) {
    unsafe {
        let dark_flag: BOOL = dark.into();
        let _ = DwmSetWindowAttribute(
            h(hwnd),
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_flag as *const _ as *const _,
            size_of::<BOOL>() as u32,
        );
        // COLORREF is 0x00BBGGRR.
        let (r, g, b) = ((caption_rgb >> 16) & 0xff, (caption_rgb >> 8) & 0xff, caption_rgb & 0xff);
        let color = COLORREF(r | (g << 8) | (b << 16));
        let _ = DwmSetWindowAttribute(
            h(hwnd),
            DWMWA_CAPTION_COLOR,
            &color as *const _ as *const _,
            size_of::<COLORREF>() as u32,
        );
    }
}

/// Bring one of PinIt's own windows to the front, even when another app has
/// the focus (a second launch, the tray, the show/hide hotkey).
pub fn force_foreground(hwnd: Hwnd) {
    unsafe {
        if IsIconic(h(hwnd)).as_bool() {
            let _ = ShowWindow(h(hwnd), SW_RESTORE);
        }
        let _ = SetForegroundWindow(h(hwnd));
    }
}

/// Keep PinIt's own window in front of the windows it has pinned, or put it
/// back among the ordinary ones, just behind `behind` (the window the user
/// switched to).
pub fn set_own_topmost(hwnd: Hwnd, on: bool, behind: Option<Hwnd>) {
    let after = match behind {
        _ if on => HWND_TOPMOST,
        // Placing it after an ordinary window also ends always-on-top.
        Some(b) if is_valid_window(b) && !is_topmost(b) => h(b),
        _ => HWND_NOTOPMOST,
    };
    unsafe {
        let _ = SetWindowPos(h(hwnd), Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// PinIt's icon in its title bar and on the taskbar, in exactly the sizes
/// Windows shows there. Slint hands over one large picture, which Windows
/// shrinks roughly.
pub fn set_own_icon(hwnd: Hwnd) {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    unsafe {
        let dpi = GetDpiForWindow(h(hwnd)).max(96);
        let instance = GetModuleHandleW(None).unwrap_or_default();
        for (which, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let size = GetSystemMetricsForDpi(metric, dpi);
            // Shared: Windows keeps one per size and frees it itself.
            if let Ok(icon) = LoadImageW(Some(instance.into()), PCWSTR(1 as _), IMAGE_ICON, size, size, LR_SHARED) {
                SendMessageW(h(hwnd), WM_SETICON, Some(WPARAM(which as usize)), Some(LPARAM(icon.0 as isize)));
            }
        }
    }
}

/// PinIt's window has a maximum width, so maximizing it makes no sense.
pub fn disable_maximize(hwnd: Hwnd) {
    unsafe {
        let style = GetWindowLongW(h(hwnd), GWL_STYLE) as u32;
        if style & WS_MAXIMIZEBOX.0 != 0 {
            SetWindowLongW(h(hwnd), GWL_STYLE, (style & !WS_MAXIMIZEBOX.0) as i32);
        }
    }
}

/// Whether a title bar at (x, y) could be grabbed: some monitor is there.
pub fn is_on_a_monitor(x: i32, y: i32) -> bool {
    unsafe { !MonitorFromPoint(windows::Win32::Foundation::POINT { x, y }, MONITOR_DEFAULTTONULL).is_invalid() }
}

/// The monitor a window is on: its full area and the part the taskbar leaves.
pub fn monitor_areas(hwnd: Hwnd) -> Option<(RECT, RECT)> {
    unsafe {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(MonitorFromWindow(h(hwnd), MONITOR_DEFAULTTONEAREST), &mut info).ok().ok()?;
        Some((info.rcMonitor, info.rcWork))
    }
}

/// The modifiers and the shortcut key held down right now, as of the keyboard
/// message being handled.
pub fn pressed_keys() -> (u32, Option<u32>) {
    use crate::shortcuts::{usable_keys, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN};
    const MODIFIERS: [(u32, i32); 5] =
        [(MOD_WIN, 0x5B), (MOD_WIN, 0x5C), (MOD_CONTROL, 0x11), (MOD_ALT, 0x12), (MOD_SHIFT, 0x10)];
    let down = |vk: i32| unsafe { GetKeyState(vk) } < 0;
    let mods = MODIFIERS.iter().filter(|(_, vk)| down(*vk)).fold(0, |m, (bit, _)| m | bit);
    (mods, usable_keys().find(|&vk| down(vk as i32)))
}

/// What a punctuation key types on the user's keyboard layout: the key a US
/// keyboard labels ";" is "Ö" on a German one.
pub fn key_label(vk: u32) -> Option<String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{MapVirtualKeyW, MAPVK_VK_TO_CHAR};
    // The top bit marks an accent that waits for the next letter.
    let c = char::from_u32(unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_CHAR) } & 0x7fff_ffff)?;
    (!c.is_control() && !c.is_whitespace()).then(|| c.to_uppercase().to_string())
}

pub fn is_windows_11() -> bool {
    // Windows 11 is build 22000 and later. RtlGetVersion isn't fooled by the
    // compatibility shims that make GetVersionEx lie.
    #[repr(C)]
    struct OsVersionInfo {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
    }
    let mut info = OsVersionInfo { size: size_of::<OsVersionInfo>() as u32, major: 0, minor: 0, build: 0, platform: 0, csd: [0; 128] };
    unsafe { RtlGetVersion(&mut info) };
    info.build >= 22000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_names() {
        assert_eq!(file_stem("notepad.exe"), "notepad");
        assert_eq!(file_stem("GAME.EXE"), "GAME");
        assert_eq!(file_stem("é.x"), "é.x");
        assert_eq!(file_name(r"C:\Windows\notepad.exe"), "notepad.exe");
        assert_eq!(app_name(r"C:\nowhere\some-tool.exe"), "some-tool");
        assert_eq!(app_name(""), "");
    }

    #[test]
    fn opacity_round_trips() {
        for p in 0..=100 {
            assert_eq!(alpha_to_percent(percent_to_alpha(p) as i32), p);
        }
        assert_eq!(percent_to_alpha(100), 255);
        assert_eq!(percent_to_alpha(150), 255);
        assert_eq!(alpha_to_percent(-3), 0);
    }

    #[test]
    fn shell_classes_are_not_pinnable() {
        assert!(is_shell_class("Shell_TrayWnd"));
        assert!(is_shell_class("Progman"));
        assert!(!is_shell_class("Notepad"));
    }
}
