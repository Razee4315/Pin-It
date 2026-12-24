//! shortcuts — parse the Tauri-style shortcut strings stored in pinned.json
//! ("super+ctrl+KeyT") into RegisterHotKey modifiers and a virtual-key code,
//! and back into what the user sees ("Win", "Ctrl", "T").

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;

/// Keys with a name rather than a letter or digit: the token stored in
/// pinned.json, the label shown to the user, and the virtual-key code.
const NAMED_KEYS: &[(&str, &str, u32)] = &[
    ("Equal", "=", 0xBB),
    ("Minus", "-", 0xBD),
    ("Comma", ",", 0xBC),
    ("Period", ".", 0xBE),
    ("Slash", "/", 0xBF),
    ("Semicolon", ";", 0xBA),
    ("Quote", "'", 0xDE),
    ("BracketLeft", "[", 0xDB),
    ("BracketRight", "]", 0xDD),
    ("Backslash", "\\", 0xDC),
    ("Backquote", "`", 0xC0),
    ("Space", "Space", 0x20),
    ("ArrowUp", "Up", 0x26),
    ("ArrowDown", "Down", 0x28),
    ("ArrowLeft", "Left", 0x25),
    ("ArrowRight", "Right", 0x27),
    ("Home", "Home", 0x24),
    ("End", "End", 0x23),
    ("PageUp", "Page Up", 0x21),
    ("PageDown", "Page Down", 0x22),
    ("Insert", "Insert", 0x2D),
    ("Delete", "Delete", 0x2E),
    ("NumpadAdd", "Num +", 0x6B),
    ("NumpadSubtract", "Num -", 0x6D),
    ("NumpadMultiply", "Num *", 0x6A),
    ("NumpadDivide", "Num /", 0x6F),
    ("NumpadDecimal", "Num .", 0x6E),
    ("Numpad0", "Num 0", 0x60),
    ("Numpad1", "Num 1", 0x61),
    ("Numpad2", "Num 2", 0x62),
    ("Numpad3", "Num 3", 0x63),
    ("Numpad4", "Num 4", 0x64),
    ("Numpad5", "Num 5", 0x65),
    ("Numpad6", "Num 6", 0x66),
    ("Numpad7", "Num 7", 0x67),
    ("Numpad8", "Num 8", 0x68),
    ("Numpad9", "Num 9", 0x69),
];

const VK_F1: u32 = 0x70;
const FUNCTION_KEYS: u32 = 24;

/// "F1".."F24" -> 1..24.
fn function_key(token: &str) -> Option<u32> {
    let rest = token.strip_prefix(['F', 'f'])?;
    let n: u32 = rest.parse().ok()?;
    (1..=FUNCTION_KEYS).contains(&n).then_some(n)
}

fn single_char(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let c = chars.next()?;
    chars.next().is_none().then_some(c)
}

fn key_from_token(token: &str) -> Option<u32> {
    if let Some(c) = token.strip_prefix("Key").and_then(single_char)
        && c.is_ascii_alphabetic()
    {
        return Some(c.to_ascii_uppercase() as u32);
    }
    if let Some(c) = token.strip_prefix("Digit").and_then(single_char)
        && c.is_ascii_digit()
    {
        return Some(c as u32);
    }
    if let Some(n) = function_key(token) {
        return Some(VK_F1 + n - 1);
    }
    if let Some(&(_, _, vk)) = NAMED_KEYS.iter().find(|k| k.0.eq_ignore_ascii_case(token)) {
        return Some(vk);
    }
    // Hand-written configs: a bare character such as "T", "5", "=" or "-".
    let c = single_char(token)?;
    if let Some(&(_, _, vk)) = NAMED_KEYS.iter().find(|k| k.1 == token) {
        return Some(vk);
    }
    c.is_ascii_alphanumeric().then(|| c.to_ascii_uppercase() as u32)
}

fn modifier(token: &str) -> Option<u32> {
    match token.to_ascii_lowercase().as_str() {
        "super" | "meta" | "win" | "cmd" => Some(MOD_WIN),
        "ctrl" | "control" => Some(MOD_CONTROL),
        "alt" => Some(MOD_ALT),
        "shift" => Some(MOD_SHIFT),
        _ => None,
    }
}

/// Parse "super+ctrl+KeyT" into (modifiers, virtual key).
pub fn parse(s: &str) -> Option<(u32, u32)> {
    let mut mods = 0;
    let mut vk = None;
    for token in s.split('+').map(str::trim).filter(|t| !t.is_empty()) {
        match modifier(token) {
            Some(m) => mods |= m,
            None => vk = Some(key_from_token(token)?),
        }
    }
    Some((mods, vk?))
}

/// Shift alone would steal ordinary typing, so every shortcut needs Win, Ctrl or Alt.
pub fn has_safe_modifier(mods: u32) -> bool {
    mods & (MOD_WIN | MOD_CONTROL | MOD_ALT) != 0
}

fn label_for_token(token: &str) -> String {
    if let Some(rest) = token.strip_prefix("Key").filter(|r| r.len() == 1) {
        return rest.to_uppercase();
    }
    if let Some(rest) = token.strip_prefix("Digit").filter(|r| r.len() == 1) {
        return rest.to_string();
    }
    if function_key(token).is_some() {
        return token.to_uppercase();
    }
    if let Some(k) = NAMED_KEYS.iter().find(|k| k.0.eq_ignore_ascii_case(token)) {
        return k.1.to_string();
    }
    token.to_string()
}

/// What the user sees: ["Win", "Ctrl", "T"]. `on_layout` says what a key
/// types on the user's keyboard layout; it is asked about punctuation keys.
pub fn display_tokens(s: &str, on_layout: impl Fn(u32) -> Option<String>) -> Vec<String> {
    s.split('+')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| match modifier(t) {
            Some(MOD_WIN) => "Win".into(),
            Some(MOD_CONTROL) => "Ctrl".into(),
            Some(MOD_ALT) => "Alt".into(),
            Some(MOD_SHIFT) => "Shift".into(),
            _ => match key_from_token(t) {
                Some(vk @ 0xBA..=0xDE) => on_layout(vk).unwrap_or_else(|| label_for_token(t)),
                _ => label_for_token(t),
            },
        })
        .collect()
}

/// Every virtual key a shortcut can use, for finding the one being pressed.
pub fn usable_keys() -> impl Iterator<Item = u32> {
    ('A'..='Z')
        .chain('0'..='9')
        .map(|c| c as u32)
        .chain(VK_F1..VK_F1 + FUNCTION_KEYS)
        .chain(NAMED_KEYS.iter().map(|k| k.2))
}

/// The stored form of a key combination: "super+ctrl+KeyT". None for a key
/// shortcuts can't use.
pub fn build(mods: u32, vk: u32) -> Option<String> {
    let key = match vk {
        0x41..=0x5A => format!("Key{}", vk as u8 as char),
        0x30..=0x39 => format!("Digit{}", vk as u8 as char),
        _ if (VK_F1..VK_F1 + FUNCTION_KEYS).contains(&vk) => format!("F{}", vk - VK_F1 + 1),
        _ => NAMED_KEYS.iter().find(|k| k.2 == vk)?.0.to_string(),
    };
    let mut parts = Vec::new();
    for (bit, name) in [(MOD_WIN, "super"), (MOD_CONTROL, "ctrl"), (MOD_ALT, "alt"), (MOD_SHIFT, "shift")] {
        if mods & bit != 0 {
            parts.push(name.to_string());
        }
    }
    parts.push(key);
    Some(parts.join("+"))
}

/// The modifiers alone, as the user sees them.
pub fn modifier_labels(mods: u32) -> Vec<String> {
    [(MOD_WIN, "Win"), (MOD_CONTROL, "Ctrl"), (MOD_ALT, "Alt"), (MOD_SHIFT, "Shift")]
        .into_iter()
        .filter(|(bit, _)| mods & bit != 0)
        .map(|(_, name)| name.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defaults() {
        assert_eq!(parse("super+ctrl+KeyT"), Some((MOD_WIN | MOD_CONTROL, 'T' as u32)));
        assert_eq!(parse("super+ctrl+Equal"), Some((MOD_WIN | MOD_CONTROL, 0xBB)));
        assert_eq!(parse("ctrl+alt+shift+F13"), Some((MOD_CONTROL | MOD_ALT | MOD_SHIFT, 0x7C)));
        assert_eq!(parse("ctrl+Digit5"), Some((MOD_CONTROL, '5' as u32)));
        assert_eq!(parse("Ctrl + t"), Some((MOD_CONTROL, 'T' as u32)));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(parse("super+ctrl"), None);
        assert_eq!(parse("super+Nonsense"), None);
        assert_eq!(parse("F25"), None);
        assert!(!has_safe_modifier(MOD_SHIFT));
        assert!(has_safe_modifier(MOD_ALT));
    }

    #[test]
    fn displays_and_round_trips() {
        assert_eq!(display_tokens("super+ctrl+Equal", |_| None), ["Win", "Ctrl", "="]);
        assert_eq!(display_tokens("ctrl+Semicolon", |_| Some("Ö".into())), ["Ctrl", "Ö"]);
        for s in ["super+ctrl+KeyT", "ctrl+alt+F9", "alt+shift+PageDown", "ctrl+Digit0", "super+Backslash"] {
            let (mods, vk) = parse(s).unwrap();
            assert_eq!(build(mods, vk).as_deref(), Some(s));
        }
        assert_eq!(display_tokens("ctrl+NumpadAdd", |_| None), ["Ctrl", "Num +"]);
        assert_eq!(modifier_labels(MOD_SHIFT | MOD_WIN), ["Win", "Shift"]);
        assert!(display_tokens("", |_| None).is_empty());
    }

    #[test]
    fn every_usable_key_round_trips() {
        for vk in usable_keys() {
            let s = build(MOD_CONTROL, vk).expect("usable keys can be stored");
            assert_eq!(parse(&s), Some((MOD_CONTROL, vk)), "{s}");
        }
        assert_eq!(build(MOD_CONTROL, 0x1B), None); // Esc
    }
}
