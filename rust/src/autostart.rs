//! autostart — "Start PinIt with Windows", kept where Windows itself reads
//! it: the per-user Run key. The registry is the single source of truth (the
//! installer can switch autostart on too, so a flag in pinned.json would
//! drift out of step).

use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ,
};
use windows::core::{w, HSTRING, PCWSTR};

fn value_name() -> HSTRING {
    HSTRING::from(format!("PinIt{}", crate::instance_suffix()))
}

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Where Task Manager and Settings > Startup note that the user switched an
/// entry off. The Run value stays, but Windows ignores it.
const APPROVED_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");

/// The command Windows runs at login, if there is one.
fn command() -> Option<String> {
    let mut size = 0u32;
    unsafe {
        let r = RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, &value_name(), RRF_RT_REG_SZ, None, None, Some(&mut size));
        r.is_ok().then_some(())?;
        let mut buf = vec![0u16; size as usize / 2 + 1];
        size = (buf.len() * 2) as u32;
        let r = RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            &value_name(),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        );
        r.is_ok().then_some(())?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

/// Switched off in Task Manager: the first byte is odd.
fn switched_off_in_windows() -> bool {
    let mut data = [0u8; 64];
    let mut size = data.len() as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            APPROVED_KEY,
            &value_name(),
            RRF_RT_REG_BINARY,
            None,
            Some(data.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
    };
    r.is_ok() && size > 0 && data[0] & 1 == 1
}

pub fn is_enabled() -> bool {
    command().is_some() && !switched_off_in_windows()
}

/// The exe in `"C:\\x\\PinIt.exe" --minimized`.
fn exe_in(command: &str) -> &str {
    match command.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(rest),
        None => command.split(" --").next().unwrap_or(command).trim(),
    }
}

/// A portable PinIt that was moved leaves its startup entry pointing at
/// nothing. Point it at this copy; an entry whose exe still exists is left be.
pub fn repair() {
    if let Some(command) = command()
        && !std::path::Path::new(exe_in(&command)).exists()
        && write_command()
    {
        crate::logfile::info!("Startup entry pointed at a missing file; updated it");
    }
}

/// Launch hidden in the tray at login, not with the window open.
fn write_command() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let command = format!("\"{}\" --minimized", exe.display());
    let wide: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            &value_name(),
            REG_SZ.0,
            Some(wide.as_ptr() as *const _),
            (wide.len() * 2) as u32,
        )
        .is_ok()
    }
}

pub fn set_enabled(enabled: bool) -> bool {
    unsafe {
        if !enabled {
            let r = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, &value_name());
            return r.is_ok() || command().is_none();
        }
        // The user is switching it on here, which outranks an earlier "off"
        // in Task Manager; without this the check box would do nothing.
        if switched_off_in_windows() {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, APPROVED_KEY, &value_name());
        }
    }
    write_command()
}

#[cfg(test)]
mod tests {
    use super::exe_in;

    #[test]
    fn finds_the_exe_in_a_startup_command() {
        assert_eq!(exe_in(r#""C:\Program Files\PinIt.exe" --minimized"#), r"C:\Program Files\PinIt.exe");
        assert_eq!(exe_in(r"C:\Tools\PinIt.exe --minimized"), r"C:\Tools\PinIt.exe");
        assert_eq!(exe_in(r"C:\Tools\PinIt.exe"), r"C:\Tools\PinIt.exe");
    }
}
