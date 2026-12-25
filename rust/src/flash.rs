//! flash — a brief coloured outline around another app's window, and a small
//! badge at its top that says what just happened ("Pinned", "70%").
//!
//! PinIt's on-screen feedback: it appears where the user is looking the
//! moment a window is pinned, unpinned or faded, and points out which window a
//! row in the list belongs to. Outline and badge are click-through,
//! never-focused layered windows that fade out by themselves (or simply
//! disappear when Windows animations are off).

use std::cell::RefCell;
use std::mem::size_of;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GdiFlush, GetDC, ReleaseDC,
    SelectObject, SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CALCRECT,
    DT_NOPREFIX, DT_SINGLELINE, FW_SEMIBOLD, HDC, OUT_DEFAULT_PRECIS, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

use crate::win::{self, Hwnd};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Pinned,
    Unpinned,
    Hover,
}

/// PinIt's copper, as used in the window.
pub const ACCENT: [u8; 3] = [0xc4, 0x94, 0x64];

const OUTLINE_HOLD: Duration = Duration::from_millis(300);
/// Time to notice the badge, plus reading time per character.
const BADGE_HOLD: Duration = Duration::from_millis(850);
const BADGE_READ: Duration = Duration::from_millis(40);
const FADE: Duration = Duration::from_millis(250);

struct Overlay {
    hwnd: HWND,
    started: Instant,
    /// None: stays until `hide()`.
    hold: Option<Duration>,
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

thread_local! {
    static OUTLINE: RefCell<Option<Overlay>> = const { RefCell::new(None) };
    static BADGE: RefCell<Option<Overlay>> = const { RefCell::new(None) };
    static TIMER: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_NCHITTEST {
            return LRESULT(HTTRANSPARENT as isize);
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

fn register_class() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: GetModuleHandleW(None).unwrap_or_default().into(),
            lpszClassName: w!("PinItOutline"),
            ..Default::default()
        };
        RegisterClassW(&wc);
    });
}

/// Show the outline around `target`. `Hover` stays until `hide()`; the others
/// fade out by themselves.
pub fn show(target: Hwnd, kind: Kind) {
    hide();
    if unsafe { IsIconic(HWND(target as *mut _)).as_bool() } {
        return;
    }
    let Some(rect) = win::frame_rect(target) else { return };
    let scale = scale_of(target);
    let border = (4.0 * scale).round();
    let radius = if win::is_windows_11() { 8.0 * scale } else { 0.0 };
    let color = color_of(kind);

    // Grow the overlay a little so the outline sits just outside the window.
    let pad = (border / 2.0) as i32;
    let (w, h) = (rect.right - rect.left + 2 * pad, rect.bottom - rect.top + 2 * pad);
    let hold = (kind != Kind::Hover).then_some(OUTLINE_HOLD);
    let overlay = Overlay::create(rect.left - pad, rect.top - pad, w, h, hold, |_, pixels| {
        paint_outline(pixels, w, h, border, radius, color);
    });
    OUTLINE.with(|o| *o.borrow_mut() = overlay);
    if hold.is_some() {
        start_timer();
    }
}

/// Show `text` in a small badge at the top of `target`. Replaces the badge
/// before it, so holding an opacity key counts along.
pub fn badge(target: Hwnd, kind: Kind, text: &str) {
    if unsafe { IsIconic(HWND(target as *mut _)).as_bool() } {
        return;
    }
    let Some(rect) = win::frame_rect(target) else { return };
    let scale = scale_of(target);
    let px = |v: f32| (v * scale).round() as i32;
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let (text_w, text_h) = measure(&mut wide, px(15.0));
    let (dot, gap, side) = (px(8.0), px(8.0), px(14.0));
    let (w, h) = (side + dot + gap + text_w + side, text_h + 2 * px(7.0));

    // Centred near the top of the window, but always on the screen: a window
    // can hang over the edge.
    let (mut x, mut y) = ((rect.left + rect.right - w) / 2, rect.top + px(14.0));
    if let Some((_, work)) = win::monitor_areas(target) {
        x = x.min(work.right - w - px(8.0)).max(work.left + px(8.0));
        y = y.min(work.bottom - h - px(8.0)).max(work.top + px(8.0));
    }
    let overlay = Overlay::create(x, y, w, h, Some(BADGE_HOLD + BADGE_READ * text.chars().count() as u32), |dc, pixels| {
        // GDI knows no transparency: draw the text white on black, then use
        // its brightness as how much of the text colour to mix in.
        let mut r = RECT { left: side + dot + gap, top: (h - text_h) / 2, right: w, bottom: h };
        unsafe {
            let font = badge_font(px(15.0));
            let old = SelectObject(dc, font.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0x00ff_ffff));
            DrawTextW(dc, &mut wide, &mut r, DT_SINGLELINE | DT_NOPREFIX);
            let _ = GdiFlush();
            SelectObject(dc, old);
            let _ = DeleteObject(font.into());
        }
        paint_badge(pixels, w, h, (side + dot / 2) as f32, dot as f32 / 2.0, color_of(kind));
    });
    BADGE.with(|b| *b.borrow_mut() = overlay);
    start_timer();
}

/// Take the outline away at once. A badge fades out by itself.
pub fn hide() {
    let old = OUTLINE.with(|o| o.borrow_mut().take());
    drop(old);
}

/// The pointer left the row: take its outline away, but let one that fades
/// by itself finish.
pub fn end_hover() {
    if OUTLINE.with(|o| o.borrow().as_ref().is_some_and(|o| o.hold.is_none())) {
        hide();
    }
}

pub fn hide_all() {
    hide();
    let old = BADGE.with(|b| b.borrow_mut().take());
    drop(old);
    TIMER.with(|t| t.borrow_mut().take());
}

fn scale_of(target: Hwnd) -> f32 {
    unsafe { GetDpiForWindow(HWND(target as *mut _)) }.max(96) as f32 / 96.0
}

fn color_of(kind: Kind) -> [u8; 3] {
    match kind {
        Kind::Pinned | Kind::Hover => ACCENT,
        Kind::Unpinned => [0x9a, 0x94, 0x8a],
    }
}

fn badge_font(height: i32) -> windows::Win32::Graphics::Gdi::HFONT {
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            FW_SEMIBOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe UI"),
        )
    }
}

fn measure(text: &mut [u16], font_height: i32) -> (i32, i32) {
    let mut r = RECT::default();
    unsafe {
        let dc = CreateCompatibleDC(None);
        let font = badge_font(font_height);
        let old = SelectObject(dc, font.into());
        DrawTextW(dc, text, &mut r, DT_SINGLELINE | DT_NOPREFIX | DT_CALCRECT);
        SelectObject(dc, old);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
    }
    (r.right - r.left, r.bottom - r.top)
}

fn start_timer() {
    TIMER.with(|t| {
        let mut t = t.borrow_mut();
        if t.is_none() {
            let timer = slint::Timer::default();
            timer.start(slint::TimerMode::Repeated, Duration::from_millis(16), tick);
            *t = Some(timer);
        }
    });
}

fn tick() {
    let mut busy = false;
    for slot in [&OUTLINE, &BADGE] {
        let done = slot.with(|c| c.borrow().as_ref().is_some_and(Overlay::fade));
        if done {
            let old = slot.with(|c| c.borrow_mut().take());
            drop(old);
        }
        busy |= slot.with(|c| c.borrow().as_ref().is_some_and(|o| o.hold.is_some()));
    }
    if !busy {
        TIMER.with(|t| t.borrow_mut().take());
    }
}

impl Overlay {
    /// A click-through overlay window at a place on the screen, showing what
    /// `paint` draws into its premultiplied BGRA pixels.
    fn create(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        hold: Option<Duration>,
        paint: impl FnOnce(HDC, &mut [u8]),
    ) -> Option<Overlay> {
        if w <= 0 || h <= 0 || w > 16384 || h > 16384 {
            return None;
        }
        register_class();
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                w!("PinItOutline"),
                w!(""),
                WS_POPUP,
                x,
                y,
                w,
                h,
                None,
                None,
                Some(GetModuleHandleW(None).unwrap_or_default().into()),
                None,
            )
            .ok()?;

            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            ReleaseDC(None, screen);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                let _ = DestroyWindow(hwnd);
                return None;
            };
            let old = SelectObject(dc, bitmap.into());
            paint(dc, std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize));

            let overlay = Overlay { hwnd, started: Instant::now(), hold };
            let _ = UpdateLayeredWindow(
                hwnd,
                None,
                Some(&POINT { x, y }),
                Some(&SIZE { cx: w, cy: h }),
                Some(dc),
                Some(&POINT { x: 0, y: 0 }),
                COLORREF(0),
                Some(&blend(255)),
                ULW_ALPHA,
            );
            // Windows keeps its own copy of the picture.
            SelectObject(dc, old);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Some(overlay)
        }
    }

    /// One animation step. True when the overlay has had its time.
    fn fade(&self) -> bool {
        let Some(hold) = self.hold else { return false };
        let t = self.started.elapsed();
        if t < hold {
            return false;
        }
        if !win::animations_enabled() {
            return t >= hold + FADE;
        }
        let f = (t - hold).as_secs_f32() / FADE.as_secs_f32();
        if f >= 1.0 {
            return true;
        }
        let eased = 1.0 - (1.0 - f) * (1.0 - f);
        self.set_alpha(((1.0 - eased) * 255.0) as u8);
        false
    }

    /// Change only how strongly the picture shows. Handing it over again on
    /// every step would copy the whole window's worth of pixels.
    fn set_alpha(&self, alpha: u8) {
        unsafe {
            // Microsoft's page asks for no flags without a source, but then the
            // call reports success and the alpha stays as it was.
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                None,
                None,
                None,
                None,
                COLORREF(0),
                Some(&blend(alpha)),
                ULW_ALPHA,
            );
        }
    }
}

fn blend(alpha: u8) -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: AC_SRC_ALPHA as u8,
    }
}

/// Draw an anti-aliased rounded-rectangle outline into premultiplied BGRA.
/// Only the band along the edges is computed; the inside stays transparent.
fn paint_outline(px: &mut [u8], w: i32, h: i32, border: f32, radius: f32, rgb: [u8; 3]) {
    let half = border / 2.0;
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let (hx, hy) = (cx - half, cy - half); // half extents of the stroke's centre line
    let r = radius.min(hx).min(hy);
    let band = (border + radius + 2.0).ceil() as i32;

    let mut shade = |x: i32, y: i32| {
        let (px_, py_) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let qx = px_.abs() - (hx - r);
        let qy = py_.abs() - (hy - r);
        let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
        let d = outside + qx.max(qy).min(0.0) - r; // signed distance to centre line
        let a = (half + 0.5 - d.abs()).clamp(0.0, 1.0);
        if a > 0.0 {
            let i = ((y * w + x) * 4) as usize;
            let a8 = (a * 255.0) as u32;
            px[i] = ((rgb[2] as u32 * a8) / 255) as u8;
            px[i + 1] = ((rgb[1] as u32 * a8) / 255) as u8;
            px[i + 2] = ((rgb[0] as u32 * a8) / 255) as u8;
            px[i + 3] = a8 as u8;
        }
    };

    for y in 0..h {
        if y < band || y >= h - band {
            for x in 0..w {
                shade(x, y);
            }
        } else {
            for x in (0..band.min(w)).chain((w - band).max(0)..w) {
                shade(x, y);
            }
        }
    }
}

/// Turn white-on-black text into a dark pill with a coloured dot and light
/// text, as premultiplied BGRA.
fn paint_badge(px: &mut [u8], w: i32, h: i32, dot_x: f32, dot_r: f32, dot: [u8; 3]) {
    const BACK: [f32; 3] = [38.0, 34.0, 30.0];
    const TEXT: [f32; 3] = [247.0, 245.0, 240.0];
    const STRENGTH: f32 = 0.95;
    let r = h as f32 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // Distance into the pill: its ends are half circles.
            let cx = fx.clamp(r, w as f32 - r);
            let inside = (r - ((fx - cx).powi(2) + (fy - r).powi(2)).sqrt() + 0.5).clamp(0.0, 1.0);
            let text = px[i + 1] as f32 / 255.0;
            let on_dot = (dot_r - ((fx - dot_x).powi(2) + (fy - r).powi(2)).sqrt() + 0.5).clamp(0.0, 1.0);
            let a = inside * STRENGTH;
            for c in 0..3 {
                let v = BACK[c] + (TEXT[c] - BACK[c]) * text;
                let v = v + (dot[c] as f32 - v) * on_dot;
                px[i + 2 - c] = (v * a).round() as u8;
            }
            px[i + 3] = (a * 255.0).round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_pixels() {
        let (w, h) = (60, 20);
        let mut px = vec![0u8; (w * h * 4) as usize];
        px[((10 * w + 40) * 4 + 1) as usize] = 255; // one pixel of text
        paint_badge(&mut px, w, h, 12.0, 4.0, ACCENT);
        let at = |x: i32, y: i32| {
            let i = ((y * w + x) * 4) as usize;
            [px[i + 2], px[i + 1], px[i], px[i + 3]]
        };
        assert_eq!(at(0, 0), [0, 0, 0, 0], "outside the rounded corner");
        assert_eq!(at(30, 10), [36, 32, 29, 242]);
        assert!(at(40, 10)[0] > 230, "text is light");
        assert!(at(12, 10)[0] > 180 && at(12, 10)[2] < 100, "the dot is copper");
    }
}
