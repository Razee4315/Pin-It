//! pins — which windows are pinned, and keeping them that way.
//!
//! Pure bookkeeping over `win`: no UI, no timers. The app calls `reenforce`
//! on a timer and when the foreground window changes, and saves whatever
//! `saved()` returns.

use crate::store::{title_key, SavedPin};
use crate::win::{self, Hwnd};

#[derive(Clone, Debug)]
pub struct Pinned {
    pub hwnd: Hwnd,
    pub title: String,
    pub process: String,
    pub app: String,  // display name, "Google Chrome"
    pub opacity: i32, // percent
    pub click_through: bool,
    pid: u32,                        // Windows reuses handles; this tells a new owner apart
    original: Option<win::Layering>, // its own transparency settings
    was_layered: bool,               // had WS_EX_LAYERED before PinIt touched it
    was_topmost: bool,               // was already always-on-top (Task Manager, players)
    was_click_through: bool,         // already let clicks through
    opacity_changed: bool,           // PinIt changed its opacity, so undo that on unpin
    shared_title: bool,              // an unpinned window of the app has the same title
}

impl Pinned {
    /// The window is still open, and still the one that was pinned.
    fn is_open(&self) -> bool {
        win::is_valid_window(self.hwnd) && win::process_id(self.hwnd) == self.pid
    }

    fn to_saved(&self) -> SavedPin {
        SavedPin {
            process_name: self.process.clone(),
            title: self.title.clone(),
            app: self.app.clone(),
            opacity: win::percent_to_alpha(self.opacity) as i32,
            click_through: self.click_through,
            was_layered: self.was_layered,
            was_topmost: self.was_topmost,
            was_click_through: self.was_click_through,
            own_layering: self.original.filter(|_| self.was_layered).map(win::Layering::to_saved),
            window: win::identity(self.hwnd).filter(|id| id.process == self.pid),
            shared_title: self.shared_title,
            unsure: false,
            extra: Default::default(),
        }
    }

    /// Give the window back the way PinIt found it, if it is still open.
    fn release(&self) {
        if !self.is_open() {
            return;
        }
        if self.click_through && !self.was_click_through && !win::is_hung(self.hwnd) {
            win::set_click_through(self.hwnd, false);
        }
        if self.opacity_changed {
            win::restore_opacity(self.hwnd, self.was_layered, self.original);
        }
        if !self.was_topmost && !win::remove_topmost(self.hwnd) {
            crate::logfile::warning!("Could not take a window of {} off the top", self.process);
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum PinError {
    NoWindow,
    Gone,
    NotPinnable,
    /// The app has stopped answering.
    NotResponding(String),
    Blocked(String),
    NotPinned,
    /// The app draws its own transparency, so Windows won't fade it.
    CannotFade,
}

#[derive(Default)]
pub struct Reenforced {
    pub list_changed: bool,
    pub titles_changed: bool,
    pub restored: Vec<Hwnd>,
}

/// Pins the user just removed, so they can be brought back.
#[derive(Default)]
pub struct Removed {
    live: Vec<(Hwnd, SavedPin)>,
    waiting: Vec<SavedPin>,
}

#[derive(Default)]
pub struct Pins {
    pinned: Vec<Pinned>,
    pending: Vec<SavedPin>,
    /// Windows that can't be pinned (they run as administrator): not tried
    /// again and again for a waiting pin.
    refused: Vec<Hwnd>,
    session_ending: bool,
}

impl Pins {
    pub fn pinned(&self) -> &[Pinned] {
        &self.pinned
    }

    pub fn pending(&self) -> &[SavedPin] {
        &self.pending
    }

    pub fn get(&self, hwnd: Hwnd) -> Option<&Pinned> {
        self.pinned.iter().find(|p| p.hwnd == hwnd)
    }

    pub fn is_pinned(&self, hwnd: Hwnd) -> bool {
        self.get(hwnd).is_some()
    }

    /// Pinned windows and waiting pins: all that quitting lets go of.
    pub fn count(&self) -> usize {
        self.pinned.len() + self.pending.len()
    }

    pub fn is_active(&self) -> bool {
        self.count() > 0
    }

    fn find(&mut self, hwnd: Hwnd) -> Result<&mut Pinned, PinError> {
        self.pinned.iter_mut().find(|p| p.hwnd == hwnd).ok_or(PinError::NotPinned)
    }

    pub fn pin(&mut self, hwnd: Hwnd) -> Result<(), PinError> {
        if self.is_pinned(hwnd) {
            return Ok(());
        }
        if !win::is_valid_window(hwnd) {
            return Err(PinError::Gone);
        }
        if !win::is_pinnable(hwnd) {
            return Err(PinError::NotPinnable); // desktop, taskbar, Start, PinIt
        }
        let title = win::window_title(hwnd);
        let path = win::process_path(hwnd);
        let (process, app) = (win::file_name(&path), win::app_name(&path));
        if win::is_hung(hwnd) {
            return Err(PinError::NotResponding(if app.is_empty() { title } else { app }));
        }
        let was_topmost = win::is_topmost(hwnd);
        // UIPI silently ignores SetWindowPos on elevated windows; checking that
        // the style took is how we notice.
        if !win::apply_topmost(hwnd) || !win::is_topmost(hwnd) {
            crate::logfile::warning!("Pin failed for {process} (likely elevated/UIPI)");
            return Err(PinError::Blocked(app));
        }
        crate::logfile::info!("Pinned a window of {process}");
        let was_click_through = win::is_click_through(hwnd);
        // This window takes the place of one waiting pin, not all of them: two
        // saved windows of one app can share a title ("Untitled - Notepad"),
        // and the second must still be pinned when it opens.
        if let Some(i) = self.pending.iter().position(|p| p.matches(&process, &title)) {
            self.pending.remove(i);
        }
        let original = win::layering(hwnd);
        self.pinned.push(Pinned {
            hwnd,
            title,
            process,
            app,
            // An app can have made its window see-through itself.
            opacity: original.and_then(|o| o.opacity_percent()).unwrap_or(100).max(win::MIN_OPACITY),
            click_through: was_click_through,
            pid: win::process_id(hwnd),
            original,
            was_layered: win::is_layered(hwnd),
            was_topmost,
            was_click_through,
            opacity_changed: false,
            shared_title: false,
        });
        self.note_lookalikes(&win::titled_windows());
        Ok(())
    }

    pub fn unpin(&mut self, hwnd: Hwnd) -> Option<Removed> {
        let i = self.pinned.iter().position(|p| p.hwnd == hwnd)?;
        let p = self.pinned.remove(i);
        p.release();
        Some(Removed { live: vec![(hwnd, p.to_saved())], waiting: Vec::new() })
    }

    /// Unpin every window and stop waiting for the pending ones. Returns how
    /// many windows that were, and what to give `bring_back`.
    pub fn unpin_all(&mut self) -> (usize, Removed) {
        let mut removed = Removed { live: Vec::new(), waiting: std::mem::take(&mut self.pending) };
        for p in self.pinned.drain(..) {
            p.release();
            removed.live.push((p.hwnd, p.to_saved()));
        }
        (removed.live.len() + removed.waiting.len(), removed)
    }

    /// Undo an unpin: pin the windows again with their opacity and
    /// click-through. Those closed in the meantime stay unpinned.
    pub fn bring_back(&mut self, removed: Removed) {
        for (hwnd, saved) in removed.live {
            // The handle could belong to another app's window by now.
            if win::process_name(hwnd).eq_ignore_ascii_case(&saved.process_name) && self.pin(hwnd).is_ok() {
                self.apply_saved(hwnd, &saved);
            }
        }
        self.pending.extend(removed.waiting);
    }

    /// Ok(None) = now pinned, Ok(Some(_)) = now unpinned.
    pub fn toggle(&mut self, hwnd: Hwnd) -> Result<Option<Removed>, PinError> {
        if hwnd == 0 {
            return Err(PinError::NoWindow);
        }
        if let Some(removed) = self.unpin(hwnd) {
            return Ok(Some(removed));
        }
        self.pin(hwnd).map(|()| None)
    }

    pub fn set_opacity(&mut self, hwnd: Hwnd, percent: i32) -> Result<i32, PinError> {
        let p = self.find(hwnd)?;
        if !p.is_open() {
            return Err(PinError::Gone);
        }
        if win::is_hung(hwnd) {
            return Err(PinError::NotResponding(p.app.clone()));
        }
        let percent = percent.clamp(win::MIN_OPACITY, win::MAX_OPACITY);
        if percent == win::MAX_OPACITY && !p.click_through && !p.was_layered {
            // Solid again: a see-through window costs Windows extra drawing
            // work even at 100%, so make it an ordinary one.
            if p.opacity_changed {
                win::restore_opacity(hwnd, false, None);
            }
            p.opacity = percent;
            p.opacity_changed = false;
            return Ok(percent);
        }
        if !win::set_opacity_percent(hwnd, percent, p.original) {
            return Err(PinError::CannotFade);
        }
        p.opacity = percent;
        p.opacity_changed = true;
        Ok(percent)
    }

    pub fn adjust_opacity(&mut self, hwnd: Hwnd, delta: i32) -> Result<i32, PinError> {
        let current = self.find(hwnd)?.opacity;
        self.set_opacity(hwnd, current + delta)
    }

    pub fn set_click_through(&mut self, hwnd: Hwnd, enabled: bool) -> Result<(), PinError> {
        let p = self.find(hwnd)?;
        if !p.is_open() {
            return Err(PinError::Gone);
        }
        if win::is_hung(hwnd) {
            return Err(PinError::NotResponding(p.app.clone()));
        }
        // Windows only honours click-through on a layered window, and a layered
        // window needs an alpha to be drawn at all: setting the opacity does both.
        if enabled && !win::is_layered(hwnd) {
            if !win::set_opacity_percent(hwnd, p.opacity, p.original) {
                return Err(PinError::CannotFade);
            }
            p.opacity_changed = true;
        }
        if !win::set_click_through(hwnd, enabled) {
            return Err(PinError::Gone);
        }
        p.click_through = enabled;
        let opacity = p.opacity;
        if !enabled {
            self.set_opacity(hwnd, opacity)?; // drops the layer if nothing needs it now
        }
        Ok(())
    }

    /// Windows 11 sometimes drops the topmost flag; put it back, sweep out
    /// closed windows, follow title changes, and pin a pending window that has
    /// just opened.
    pub fn reenforce(&mut self) -> Reenforced {
        let mut out = Reenforced::default();
        // While Windows is closing every app, a window disappearing is not the
        // user closing it; dropping its pin would lose it across the restart.
        if self.session_ending {
            return out;
        }
        let before = self.pinned.len();
        self.pinned.retain(Pinned::is_open);
        out.list_changed = self.pinned.len() != before;

        for p in &mut self.pinned {
            if !win::is_topmost(p.hwnd) && !win::is_hung(p.hwnd) {
                win::apply_topmost(p.hwnd);
            }
            let title = win::window_title(p.hwnd);
            if !title.is_empty() && title != p.title {
                p.title = title;
                out.titles_changed = true;
            }
        }

        let open = win::titled_windows();
        out.titles_changed |= self.note_lookalikes(&open);
        if !self.pending.is_empty() {
            let unsure_before = self.pending.iter().filter(|s| s.unsure).count();
            out.restored = self.pin_waiting(&open);
            out.list_changed |= !out.restored.is_empty();
            out.titles_changed |= self.pending.iter().filter(|s| s.unsure).count() != unsure_before;
        }
        out
    }

    /// Remember for each pin whether an unpinned window of the same app shows
    /// the same title: two files called Notes.txt in different folders. After
    /// a restart nothing tells such windows apart. True if that changed.
    fn note_lookalikes(&mut self, open: &[(Hwnd, String)]) -> bool {
        let unpinned: Vec<&(Hwnd, String)> = open.iter().filter(|w| !self.is_pinned(w.0)).collect();
        let mut changed = false;
        for p in &mut self.pinned {
            let shared = unpinned.iter().any(|(hwnd, title)| {
                title_key(title) == title_key(&p.title) && win::process_name(*hwnd).eq_ignore_ascii_case(&p.process)
            });
            changed |= shared != p.shared_title;
            p.shared_title = shared;
        }
        changed
    }

    /// Pin the open windows that waiting pins belong to, but only those there
    /// is no doubt about. Pinning the wrong document, faded and perhaps out of
    /// the mouse's reach, is worse than asking the user to point it out.
    fn pin_waiting(&mut self, open: &[(Hwnd, String)]) -> Vec<Hwnd> {
        let mut restored = Vec::new();
        // The very same window, still open after PinIt ended without cleaning
        // up. Its title may have changed since.
        for saved in self.pending.clone() {
            if let Some(id) = saved.window
                && win::is_valid_window(id.handle)
                && !self.is_pinned(id.handle)
                && win::identity(id.handle) == Some(id)
                && let Some(i) = self.pending.iter().position(|s| s.window == Some(id))
                && self.take_over(i, id.handle).is_ok()
            {
                restored.push(id.handle);
            }
        }

        let mut i = 0;
        while i < self.pending.len() {
            let saved = &self.pending[i];
            let matching: Vec<Hwnd> = open
                .iter()
                .filter(|(hwnd, title)| {
                    title_key(title) == title_key(&saved.title)
                        && !self.is_pinned(*hwnd)
                        && !self.refused.contains(hwnd)
                        && saved.matches(&win::process_name(*hwnd), title)
                })
                .map(|w| w.0)
                .collect();
            let alike = self.pending.iter().filter(|s| s.matches(&saved.process_name, &saved.title)).count();
            if matching.len() > alike {
                self.pending[i].shared_title = true; // still true when one of them closes
            }
            self.pending[i].unsure = self.pending[i].shared_title && !matching.is_empty();
            if let Some(&hwnd) = matching.first()
                && !self.pending[i].unsure
                && self.take_over(i, hwnd).is_ok()
            {
                restored.push(hwnd); // the next waiting pin is at `i` now
            } else {
                i += 1;
            }
        }
        restored
    }

    /// Pin `hwnd` in place of waiting pin `index`, looking as it did. On
    /// failure the pin goes on waiting.
    fn take_over(&mut self, index: usize, hwnd: Hwnd) -> Result<(), PinError> {
        let saved = self.pending.remove(index);
        // Pinning drops a waiting pin with the window's title; that has to be
        // this one, not another.
        let others = std::mem::take(&mut self.pending);
        let result = self.pin(hwnd);
        self.pending = others;
        match result {
            Ok(()) => {
                self.apply_saved(hwnd, &saved);
                Ok(())
            }
            Err(e) => {
                if matches!(e, PinError::Blocked(_)) {
                    self.refused.push(hwnd);
                }
                self.pending.insert(index, saved);
                Err(e)
            }
        }
    }

    /// Give a window that was just pinned the state saved for it.
    fn apply_saved(&mut self, hwnd: Hwnd, saved: &SavedPin) {
        // After a crash the window still carries PinIt's changes from last
        // time, which pin() just recorded as the app's own. What was saved
        // about that very window knows better. (Files from before 3.1 don't
        // say which window it was.) A new window is as its app made it.
        let same = saved.window.is_some() && saved.window == win::identity(hwnd);
        if (same || saved.window.is_none())
            && let Ok(p) = self.find(hwnd)
        {
            p.was_topmost &= saved.was_topmost;
            p.was_click_through &= saved.was_click_through;
            if p.was_layered && !saved.was_layered {
                p.was_layered = false;
                p.original = None;
                p.opacity_changed = true;
            } else if let Some(own) = saved.own_layering {
                p.original = Some(win::Layering::from_saved(own));
                p.opacity_changed = true;
            }
        }
        self.apply_look(hwnd, saved);
    }

    /// The saved opacity and click-through.
    fn apply_look(&mut self, hwnd: Hwnd, saved: &SavedPin) {
        let _ = self.set_opacity(hwnd, win::alpha_to_percent(saved.opacity));
        if self.get(hwnd).is_some_and(|p| p.click_through != saved.click_through && !p.was_click_through) {
            let _ = self.set_click_through(hwnd, saved.click_through);
        }
    }

    /// At startup: re-pin saved windows that are open; the rest wait for
    /// their window (PinIt usually starts before the apps after a reboot).
    pub fn restore(&mut self, saved: Vec<SavedPin>) {
        self.pending.extend(saved);
        if !self.pending.is_empty() {
            self.pin_waiting(&win::titled_windows());
        }
    }

    /// The user says `hwnd` is the window waiting pin `index` belongs to.
    pub fn adopt(&mut self, index: usize, hwnd: Hwnd) -> Result<(), PinError> {
        if index >= self.pending.len() || self.is_pinned(hwnd) {
            return self.pin(hwnd);
        }
        self.take_over(index, hwnd)
    }

    pub fn forget_pending(&mut self, index: usize) -> Option<Removed> {
        (index < self.pending.len())
            .then(|| Removed { live: Vec::new(), waiting: vec![self.pending.remove(index)] })
    }

    pub fn set_session_ending(&mut self, ending: bool) {
        self.session_ending = ending;
    }

    /// On quit: give every window back. After a manual quit the pins are
    /// forgotten; at logoff/shutdown they are kept for the next login.
    pub fn release_all(&mut self) {
        for p in &self.pinned {
            p.release();
        }
        if !self.session_ending {
            self.pinned.clear();
            self.pending.clear();
        }
    }

    /// What goes into pinned.json: live pins, then the ones still waiting.
    pub fn saved(&self) -> Vec<SavedPin> {
        self.pinned.iter().map(Pinned::to_saved).chain(self.pending.iter().cloned()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waiting(title: &str) -> SavedPin {
        serde_json::from_value(serde_json::json!({ "process_name": "a.exe", "title": title })).unwrap()
    }

    #[test]
    fn forgetting_a_waiting_pin_can_be_undone() {
        let mut pins = Pins { pending: vec![waiting("one"), waiting("two")], ..Default::default() };
        assert!(pins.forget_pending(5).is_none());
        let removed = pins.forget_pending(0).unwrap();
        assert_eq!(pins.saved(), [waiting("two")]);
        pins.bring_back(removed);
        assert_eq!(pins.saved(), [waiting("two"), waiting("one")]);
    }

    #[test]
    fn unpin_all_counts_waiting_pins_and_can_be_undone() {
        let mut pins = Pins { pending: vec![waiting("one"), waiting("two")], ..Default::default() };
        assert_eq!(pins.count(), 2);
        let (count, removed) = pins.unpin_all();
        assert_eq!(count, 2);
        assert!(!pins.is_active());
        pins.bring_back(removed);
        assert_eq!(pins.saved().len(), 2);
    }

    #[test]
    fn a_failed_adoption_keeps_the_waiting_pin() {
        let mut pins = Pins { pending: vec![waiting("one")], ..Default::default() };
        assert_eq!(pins.adopt(0, 0), Err(PinError::Gone));
        assert_eq!(pins.saved(), [waiting("one")]);
    }

    #[test]
    fn errors_for_windows_that_are_not_there() {
        let mut pins = Pins::default();
        assert!(matches!(pins.toggle(0), Err(PinError::NoWindow)));
        assert_eq!(pins.set_opacity(1, 50), Err(PinError::NotPinned));
        assert_eq!(pins.adjust_opacity(1, 10), Err(PinError::NotPinned));
    }
}
