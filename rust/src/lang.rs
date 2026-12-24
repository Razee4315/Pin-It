//! The UI language: the first of the user's Windows display languages that
//! PinIt has a translation for (rust/lang/), else English, unless the user
//! chose one in Settings. PINIT_LANG (e.g. "ar" or "zh-CN") overrides both, for
//! testing a translation.

/// Bundled translations: the folder name under rust/lang/ and whether the
/// language is written right to left.
const LANGUAGES: [(&str, bool); 9] = [
    ("ar", true),
    ("bn", false),
    ("es", false),
    ("fr", false),
    ("hi", false),
    ("pt_BR", false),
    ("ru", false),
    ("ur", true),
    ("zh_CN", false),
];

pub struct Language {
    /// "" for English, the language PinIt is written in.
    pub code: &'static str,
    pub rtl: bool,
}

impl Language {
    /// The font to show this language in, or "" for PinIt's usual Segoe UI
    /// Variable. Segoe UI Variable has no Chinese, and on Windows set to
    /// another language the fallback can be a Japanese font, which lacks
    /// simplified characters such as 顶 and 选.
    pub fn font(&self) -> &'static str {
        match self.code {
            "zh_CN" => "Microsoft YaHei UI",
            _ => "",
        }
    }
}

/// What the language list in Settings offers after "Same as Windows": the
/// setting's value and the language's own name, so that people find theirs
/// whatever language PinIt is in.
pub const CHOICES: [(&str, &str); 10] = [
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("pt_BR", "Português (Brasil)"),
    ("ru", "Русский"),
    ("zh_CN", "简体中文"),
    ("hi", "हिन्दी"),
    ("bn", "বাংলা"),
    ("ur", "اردو"),
    ("ar", "العربية"),
];

/// `setting`: the language chosen in Settings, if any.
pub fn choose(setting: Option<&str>) -> Language {
    let wanted: Vec<String> = match (std::env::var("PINIT_LANG"), setting) {
        (Ok(v), _) if !v.trim().is_empty() => vec![v],
        (_, Some(code)) => vec![code.to_string()],
        _ => preferred_ui_languages(),
    };
    pick(&wanted)
}

/// The first tag in `wanted` that PinIt can show; English stops the search,
/// so someone who prefers English over, say, French gets English.
fn pick(wanted: &[String]) -> Language {
    for tag in wanted {
        let tag = tag.trim().replace('_', "-").to_ascii_lowercase();
        let base = tag.split('-').next().unwrap_or("");
        if base == "en" {
            break;
        }
        let code = match base {
            // Only Simplified Chinese is translated. Traditional Chinese
            // (Taiwan, Hong Kong, Macao) moves on to the next language.
            "zh" if tag.contains("hant") || ["tw", "hk", "mo"].iter().any(|r| tag.ends_with(&format!("-{r}"))) => continue,
            "zh" => "zh_CN",
            // Brazilian Portuguese is also the closest match for Portugal.
            "pt" => "pt_BR",
            _ => base,
        };
        if let Some(&(code, rtl)) = LANGUAGES.iter().find(|l| l.0 == code) {
            return Language { code, rtl };
        }
    }
    Language { code: "", rtl: false }
}

/// The user's Windows display languages, most preferred first, as
/// BCP-47 tags like "ur-PK". (Not the regional format: someone with an
/// English Windows and Urdu number formats gets English.)
#[cfg(windows)]
fn preferred_ui_languages() -> Vec<String> {
    use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    use windows::core::PWSTR;
    let mut count = 0u32;
    let mut len = 0u32;
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut len).is_err() || len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u16; len as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, Some(PWSTR(buf.as_mut_ptr())), &mut len).is_err() {
            return Vec::new();
        }
        // A list of NUL-terminated names, ended by an empty one.
        buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
    }
}

#[cfg(not(windows))]
fn preferred_ui_languages() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(tags: &[&str]) -> &'static str {
        pick(&tags.iter().map(|t| t.to_string()).collect::<Vec<_>>()).code
    }

    #[test]
    fn picks_the_first_translated_language() {
        assert_eq!(code(&["ur-PK"]), "ur");
        assert_eq!(code(&["de-DE", "ar-SA", "fr-FR"]), "ar");
        assert_eq!(code(&["es-419"]), "es");
        assert_eq!(code(&["ru_RU"]), "ru");
        assert_eq!(code(&["bn-BD"]), "bn");
        assert_eq!(code(&["hi-IN"]), "hi");
        assert_eq!(code(&["fr-CA"]), "fr");
    }

    #[test]
    fn english_and_unknown_languages_fall_back_to_english() {
        assert_eq!(code(&[]), "");
        assert_eq!(code(&["en-US", "ur-PK"]), "");
        assert_eq!(code(&["de-DE", "ja-JP"]), "");
    }

    #[test]
    fn chinese_and_portuguese_variants() {
        assert_eq!(code(&["zh-CN"]), "zh_CN");
        assert_eq!(code(&["zh-Hans-SG"]), "zh_CN");
        assert_eq!(code(&["zh-TW", "fr-FR"]), "fr");
        assert_eq!(code(&["zh-Hant-HK"]), "");
        assert_eq!(code(&["pt-BR"]), "pt_BR");
        assert_eq!(code(&["pt-PT"]), "pt_BR");
    }

    #[test]
    fn right_to_left() {
        let rtl = |t: &str| pick(&[t.to_string()]).rtl;
        assert!(rtl("ar-EG") && rtl("ur-IN"));
        assert!(!rtl("ru-RU") && !rtl("en-US"));
    }

    #[test]
    fn every_language_has_a_translation() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("lang");
        for (code, _) in LANGUAGES {
            assert!(dir.join(code).join("LC_MESSAGES").join("pinit.po").exists(), "{code}");
        }
    }

    /// Every text in the UI is in the template and translated in every
    /// language. A missing one would silently show in English.
    #[test]
    fn nothing_is_left_untranslated() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let msgids = |file: std::path::PathBuf| -> Vec<(String, bool)> {
            let text = std::fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
            text.split("\n\n")
                .filter_map(|entry| {
                    let id = entry.lines().find_map(|l| l.strip_prefix("msgid \""))?.strip_suffix('"')?;
                    let translated = !entry.lines().any(|l| l.starts_with("msgstr") && l.ends_with(" \"\""));
                    (!id.is_empty()).then(|| (id.to_string(), translated))
                })
                .collect()
        };
        let template: Vec<String> = msgids(root.join("lang/pinit.pot")).into_iter().map(|(id, _)| id).collect();
        for ui in ["app", "controls", "strings"] {
            let source = std::fs::read_to_string(root.join(format!("ui/{ui}.slint"))).unwrap();
            for call in source.split("@tr(\"").skip(1) {
                // Either the text, or a context followed by => and the text.
                let (first, rest) = call.split_once('"').unwrap();
                let id = match rest.trim_start().strip_prefix("=>") {
                    Some(rest) => rest.trim_start()[1..].split('"').next().unwrap(),
                    None => first,
                };
                assert!(template.iter().any(|t| t == id), "not in pinit.pot: {id}");
            }
        }
        for (code, _) in LANGUAGES {
            let ids = msgids(root.join(format!("lang/{code}/LC_MESSAGES/pinit.po")));
            assert_eq!(ids.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>(), template, "{code}");
            assert_eq!(ids.iter().find(|(_, translated)| !translated), None, "{code}");
        }
    }

    #[test]
    fn every_language_can_be_chosen() {
        for (code, _) in CHOICES {
            assert_eq!(pick(&[code.to_string()]).code, if code == "en" { "" } else { code });
        }
        for (code, _) in LANGUAGES {
            assert!(CHOICES.iter().any(|c| c.0 == code), "{code} is missing from Settings");
        }
    }

    #[test]
    fn chinese_gets_a_chinese_font() {
        assert_eq!(pick(&["zh-CN".into()]).font(), "Microsoft YaHei UI");
        assert_eq!(pick(&["ar".into()]).font(), "");
        assert_eq!(pick(&["en-US".into()]).font(), "");
    }
}
