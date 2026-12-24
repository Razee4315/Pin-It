//! border — a thin line around every pinned window, for as long as it is
//! pinned, so you can tell pinned windows from the rest at a glance.
//!
//! Each line is a window of PinIt's own, cut out to the shape of a frame and
//! placed directly behind the pinned window: it shows only where it sticks
//! out, never covers the app, and lets clicks through. Windows reports every
//! move of the pinned window's thread, and the frame follows.

use std::cell::RefCell;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateRectRgn, CreateRoundRectRgn, CreateSolidBrush, DeleteObject, SetWindowRgn, HRGN, RGN_DIFF,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

use crate::flash::ACCENT;
use crate::win::{self, Hwnd};

struct Frame {
    target: Hwnd,
    hwnd: HWND,
    hooks: Vec<HWINEVENTHOOK>,
    /// Size and line width the region was cut for.
    shape: (i32, i32, i32),
}

impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            for hook in self.hooks.drain(..) {
                let _ = UnhookWinEvent(hook);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

thread_local! {
    static FRAMES: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
}

/// Draw a border around exactly these windows.
pub fn set(targets: &[Hwnd]) {
    let gone = FRAMES.with(|f| {
        let mut frames = f.borrow_mut();
        let (keep, gone): (Vec<_>, Vec<_>) = frames.drain(..).partition(|f| targets.contains(&f.target));
        *frames = keep;
        gone
    });
    drop(gone); // outside the borrow: destroying a window runs its procedure
    for &target in targets {
        if !FRAMES.with(|f| f.borrow().iter().any(|f| f.target == target))
            && let Some(frame) = Frame::new(target)
        {
            FRAMES.with(|f| f.borrow_mut().push(frame));
        }
    }
    refresh();
}

/// Put every border back where it belongs. Following a window needs no call;
/// this is for changes in which window is in front of which.
pub fn refresh() {
    FRAMES.with(|f| {
        if let Ok(mut frames) = f.try_borrow_mut() {
            frames.iter_mut().for_each(Frame::follow);
        }
    });
}

unsafe extern "system" fn on_event(_: HWINEVENTHOOK, _: u32, hwnd: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object != OBJID_WINDOW.0 || child != 0 {
        return; // the caret, the mouse pointer, a control: not the window
    }
    FRAMES.with(|f| {
        // Busy means a border is being placed right now, which looks the
        // window's position up itself.
        if let Ok(mut frames) = f.try_borrow_mut()
            && let Some(frame) = frames.iter_mut().find(|f| f.target == hwnd.0 as Hwnd)
        {
            frame.follow();
        }
    });
}

impl Frame {
    fn new(target: Hwnd) -> Option<Frame> {
        static CLASS: std::sync::Once = std::sync::Once::new();
        unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        unsafe {
            let instance = GetModuleHandleW(None).unwrap_or_default();
            CLASS.call_once(|| {
                let [r, g, b] = ACCENT.map(u32::from);
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(wndproc),
                    hInstance: instance.into(),
                    lpszClassName: w!("PinItBorder"),
                    hbrBackground: CreateSolidBrush(COLORREF(r | g << 8 | b << 16)),
                    ..Default::default()
                };
                RegisterClassW(&wc);
            });
            // Layered + transparent is what lets clicks through to other apps:
            // the line lies on the strip where a window's edge is grabbed.
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("PinItBorder"),
                w!(""),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .ok()?;
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);

            let mut pid = 0;
            let thread = GetWindowThreadProcessId(HWND(target as *mut _), Some(&mut pid));
            let hooks = [
                (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
                (EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE),
                (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
                (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
            ]
            .into_iter()
            .map(|(first, last)| SetWinEventHook(first, last, None, Some(on_event), pid, thread, WINEVENT_OUTOFCONTEXT))
            .filter(|h| !h.is_invalid())
            .collect();
            Some(Frame { target, hwnd, hooks, shape: (0, 0, 0) })
        }
    }

    /// Move, reshape, show or hide the border to match its window.
    fn follow(&mut self) {
        let target = HWND(self.target as *mut _);
        let hide = || unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        };
        // A maximized or full-screen window has no room around it.
        if !win::is_valid_window(self.target)
            || !win::is_shown(self.target)
            || unsafe { IsIconic(target).as_bool() || IsZoomed(target).as_bool() }
        {
            return hide();
        }
        let Some(r) = win::frame_rect(self.target) else { return hide() };
        if win::monitor_areas(self.target).is_some_and(|(full, _)| covers(&r, &full)) {
            return hide();
        }
        let scale = unsafe { GetDpiForWindow(target) }.max(96) as f32 / 96.0;
        let line = (2.0 * scale).round().max(2.0) as i32;
        let (w, h) = (r.right - r.left + 2 * line, r.bottom - r.top + 2 * line);
        unsafe {
            if self.shape != (w, h, line) {
                self.shape = (w, h, line);
                let radius = if win::is_windows_11() { (8.0 * scale).round() as i32 } else { 0 };
                SetWindowRgn(self.hwnd, Some(frame_region(w, h, line, radius)), true);
            }
            // "After" the pinned window: directly behind it, and always on
            // top exactly when it is.
            let _ = SetWindowPos(
                self.hwnd,
                Some(target),
                r.left - line,
                r.top - line,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
            );
        }
    }
}

fn covers(r: &RECT, screen: &RECT) -> bool {
    r.left <= screen.left && r.top <= screen.top && r.right >= screen.right && r.bottom >= screen.bottom
}

/// The outer shape minus the inside. The caller hands the region to Windows.
unsafe fn frame_region(w: i32, h: i32, line: i32, radius: i32) -> HRGN {
    unsafe {
        let shape = |inset: i32, radius: i32| {
            if radius == 0 {
                CreateRectRgn(inset, inset, w - inset, h - inset)
            } else {
                // Region edges are exclusive, hence the + 1.
                CreateRoundRectRgn(inset, inset, w - inset + 1, h - inset + 1, 2 * radius, 2 * radius)
            }
        };
        let outer = shape(0, if radius == 0 { 0 } else { radius + line });
        let inner = shape(line, radius);
        CombineRgn(Some(outer), Some(outer), Some(inner), RGN_DIFF);
        let _ = DeleteObject(inner.into());
        outer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_screen_windows_are_recognised() {
        let screen = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        assert!(covers(&screen, &screen));
        assert!(!covers(&RECT { right: 1919, ..screen }, &screen));
    }
}
