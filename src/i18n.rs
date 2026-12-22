//! NSH's surface-local translations and the persisted language preference.
use serde::{Deserialize, Serialize};

/// Keep call sites small while delegating lookup, arguments and reactivity to NSH.
#[macro_export]
macro_rules! tr {
    ($key:literal) => {
        $crate::i18n::shared(::nsh_core::t!($key))
    };
    ($key:literal, $($rest:tt)*) => {
        $crate::i18n::shared(::nsh_core::t!($key, $($rest)*))
    };
}

/// NSH's t! reads locale reactively; no locale writes during rendering.
macro_rules! ui_tr {
    ($key:literal) => {
        move || $crate::tr!($key)
    };
}

pub(crate) use ui_tr;

pub fn shared(text: impl std::fmt::Display) -> nsh_core::prelude::SharedString {
    nsh_core::prelude::SharedString::from(text.to_string())
}

/// Cargo-only hosts and tests must provide the same catalog that `nsh` loads.
pub fn translations() -> nsh_core::i18n::Translations {
    static CATALOG: std::sync::OnceLock<nsh_core::i18n::Translations> = std::sync::OnceLock::new();
    CATALOG
        .get_or_init(|| {
            nsh_core::i18n::Translations::from_json(include_str!(concat!(
                env!("OUT_DIR"),
                "/translations.json"
            )))
            .expect("valid compiled translations")
        })
        .clone()
}

pub const EN: &str = "en";

pub const ZH: &str = "zh";

/// The language choice in the settings dialog.
///
/// `Auto` reads the system locale; the two fixed values never consult it, so
/// picking a language keeps working on a system that reports something else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "zh")]
    Chinese,
}

impl Default for Language {
    /// English is the default; `Auto` has to be asked for.
    fn default() -> Self {
        Self::English
    }
}

impl Language {
    /// Every choice, in the order the picker shows them.
    pub const ALL: [Self; 3] = [Self::Auto, Self::English, Self::Chinese];

    /// The name of the language in that language, the way every system
    /// language picker lists them. `Auto` is the one entry that is a sentence,
    /// so it is translated.
    pub fn label(self) -> String {
        match self {
            Self::Auto => nsh_core::t!("settings.lang_auto"),
            Self::English => "English".to_string(),
            Self::Chinese => "中文".to_string(),
        }
    }

    /// The key written to the settings file, and the bundle locale for a fixed
    /// choice.
    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::English => EN,
            Self::Chinese => ZH,
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.key() == key)
    }

    /// Position inside [`Language::ALL`].
    pub fn index(self) -> usize {
        Self::ALL.into_iter().position(|l| l == self).unwrap_or(0)
    }

    /// None lets NSH follow the device's preferred languages and fallbacks.
    pub fn locale(self) -> Option<nsh_core::platform::Locale> {
        match self {
            Self::Auto => None,
            Self::English => nsh_core::platform::Locale::parse(EN),
            Self::Chinese => nsh_core::platform::Locale::parse(ZH),
        }
    }

    pub fn apply(self) {
        nsh_core::i18n::set_locale(self.locale());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::prelude::*;

    #[component]
    fn I18nTestApp() -> impl IntoElement {
        let root = crate::app::root();
        // Change only this engine's signal: never persist test preferences.
        let prefs = crate::views::settings::settings();
        prefs.update(|s| s.language = Language::English);
        for (key, language) in [
            ("alt+e", Language::English),
            ("alt+z", Language::Chinese),
            ("alt+a", Language::Auto),
        ] {
            on_key(key, move |_| prefs.update(|s| s.language = language));
        }
        root
    }

    #[test]
    fn nsh_language_switch_updates_both_windows_without_remounting_document() {
        use nsh_engine::{EngineConfig, Root};
        use nsh_testing::Headless;
        use std::time::Duration;
        let mut config = EngineConfig::new(Root::of::<I18nTestApp>().translations(translations()));
        config.environment.os = nsh_core::platform::Os::MacOs;
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        config.environment.locale = nsh_core::platform::Locale::parse("zh-CN").unwrap();
        config.environment.locale_settings.languages =
            nsh_core::platform::Languages::parse(["zh-CN"]).unwrap();
        let mut app = Headless::start(config).unwrap();
        app.wait_for_within("text:Paste JSON", Duration::from_secs(3))
            .unwrap();
        app.set_clipboard(Some(r#"{"nested":{"target":42}}"#.into()));
        app.press("text:Paste JSON").unwrap();
        app.wait_for_within("id:doc-editor", Duration::from_secs(3))
            .unwrap();
        app.press("role:treeitem[/^nested:/]").unwrap();
        let editor = app.screen().id("id:doc-editor").unwrap();
        app.press("id:settings-button").unwrap();
        app.wait_for_within("text:Language", Duration::from_secs(3))
            .unwrap();
        app.press_key("alt+z").unwrap();
        app.wait_for_within("text:语言", Duration::from_secs(3))
            .unwrap();
        assert!(app.screen().texts().contains(&"原文"));
        assert_eq!(app.screen().id("id:doc-editor").unwrap(), editor);
        app.press_key("alt+e").unwrap();
        app.wait_for_within("text:Language", Duration::from_secs(3))
            .unwrap();
        assert!(app.screen().texts().contains(&"Raw"));
        app.set_environment("Chinese device", |e| {
            e.locale = nsh_core::platform::Locale::parse("zh-CN").unwrap();
            e.locale_settings.languages = nsh_core::platform::Languages::parse(["zh-CN"]).unwrap();
        })
        .unwrap();
        assert!(
            app.screen().texts().contains(&"Language"),
            "explicit English ignores device language"
        );
        app.press_key("alt+a").unwrap();
        app.wait_for_within("text:语言", Duration::from_secs(3))
            .unwrap();
        app.set_environment("Unsupported device language", |e| {
            e.locale = nsh_core::platform::Locale::parse("fr-FR").unwrap();
            e.locale_settings.languages = nsh_core::platform::Languages::parse(["fr-FR"]).unwrap();
        })
        .unwrap();
        app.wait_for_within("text:Language", Duration::from_secs(3))
            .unwrap();
        assert_eq!(app.screen().id("id:doc-editor").unwrap(), editor);
        assert!(
            app.screen()
                .accessibility(Some("role:treeitem[/^nested:/]"))
                .unwrap()
                .unwrap()
                .selected
        );
        app.press_key("escape").unwrap();
        app.press("id:doc-copy").unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap(),
            serde_json::json!({"nested":{"target":42}})
        );
        app.press_key("alt+z").unwrap();
        app.set_clipboard(Some(" \n ".into()));
        app.press_key("mod+shift+v").unwrap();
        app.wait_for_within("text:解析失败：内容为空", Duration::from_secs(3))
            .unwrap();
        app.set_clipboard(Some(r#"{"new":true}"#.into()));
        app.press_key("mod+shift+v").unwrap();
        app.wait_for_within("text:剪贴板内容", Duration::from_secs(3))
            .unwrap();
        assert!(app.screen().texts().contains(&"原文"));
    }

    #[test]
    fn default_is_english() {
        assert_eq!(Language::default(), Language::English);
        assert_eq!(Language::default().locale().unwrap().as_str(), EN);
    }

    #[test]
    fn keys_round_trip() {
        for lang in Language::ALL {
            assert_eq!(Language::from_key(lang.key()), Some(lang));
        }
        assert_eq!(Language::ALL.map(Language::index), [0, 1, 2]);
        assert_eq!(Language::from_key("fr"), None);
    }

    #[test]
    fn fixed_choices_ignore_the_system() {
        assert_eq!(Language::English.locale().unwrap().as_str(), EN);
        assert_eq!(Language::Chinese.locale().unwrap().as_str(), ZH);
    }

    #[test]
    fn auto_leaves_language_selection_to_nsh() {
        assert_eq!(Language::Auto.locale(), None);
    }

    #[test]
    fn bundled_nsh_translations_keep_fallbacks_and_arguments() {
        let t = translations();
        assert_eq!(t.locales(), [EN, ZH]);
        assert_eq!(t.translate("en", "settings.title", &[]), "Settings");
        assert_eq!(t.translate("zh-CN", "settings.title", &[]), "设置");
        assert_eq!(t.translate("fr", "settings.title", &[]), "Settings");
        assert_eq!(
            t.translate("en", "Request failed: %{err}", &[("err", "offline".into())]),
            "Request failed: offline"
        );
    }

    /// `key = value` pairs of one locale file, with `[table]` headers folded
    /// into the key the way `t!` looks them up.
    fn catalog_pairs(file: &str) -> Vec<(String, String)> {
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("locales")
                .join(file),
        )
        .unwrap();
        let mut table = String::new();
        let mut out = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[') {
                table = format!("{}.", name.trim_end_matches(']'));
                continue;
            }
            let (key, value) = line.split_once('=').unwrap();
            let key = key.trim().trim_matches('"').replace(r"\n", "\n");
            let value = value.trim().trim_matches('"').replace(r"\n", "\n");
            out.push((format!("{table}{key}"), value));
        }
        out
    }

    fn source_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                source_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }

    fn unescape_key(raw: &str) -> String {
        let mut out = String::new();
        let mut chars = raw.chars();
        while let Some(ch) = chars.next() {
            if ch != '\\' {
                out.push(ch);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        }
        out
    }

    fn tr_keys_in_source(text: &str) -> Vec<String> {
        let mut keys = Vec::new();
        let mut rest = text;
        while let Some(ix) = rest.find("tr!(") {
            // Do not mistake include_str! (or another identifier ending in tr)
            // for our translation macro.
            let is_identifier = ix > 0
                && rest[..ix]
                    .chars()
                    .next_back()
                    .is_some_and(|ch| ch.is_alphanumeric() || ch == '_');
            rest = &rest[ix + 4..];
            if is_identifier {
                continue;
            }
            rest = rest.trim_start();
            let Some(after_quote) = rest.strip_prefix('"') else {
                continue;
            };

            let mut escaped = false;
            let mut end = None;
            for (ix, ch) in after_quote.char_indices() {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    end = Some(ix);
                    break;
                }
            }

            if let Some(end) = end {
                keys.push(unescape_key(&after_quote[..end]));
                rest = &after_quote[end + 1..];
            } else {
                break;
            }
        }
        keys
    }

    fn contains_chinese(text: &str) -> bool {
        text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
    }

    /// The two locales are one catalog each: a key added for one language must
    /// be added for the other. Keys are English source strings, and English
    /// values must not fall back to Chinese copy.
    #[test]
    fn both_locales_cover_the_same_keys() {
        for stem in ["auto", "settings"] {
            let en = catalog_pairs(&format!("{stem}.en.toml"));
            let zh = catalog_pairs(&format!("{stem}.zh.toml"));
            let mut en_keys: Vec<&str> = en.iter().map(|(k, _)| k.as_str()).collect();
            let mut zh_keys: Vec<&str> = zh.iter().map(|(k, _)| k.as_str()).collect();
            en_keys.sort_unstable();
            zh_keys.sort_unstable();
            assert_eq!(en_keys, zh_keys, "{stem}: the two locales diverged");
            for key in &en_keys {
                assert!(
                    !contains_chinese(key),
                    "{stem}: key is still Chinese: {key}"
                );
            }
            for (key, value) in &en {
                assert!(!value.is_empty(), "{stem}: {key} has no English text");
                assert!(!contains_chinese(value), "{stem}: {key} is still Chinese");
            }
        }
    }

    #[test]
    fn auto_catalog_covers_all_tr_keys() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        source_files(&root.join("src"), &mut files);

        let mut keys = Vec::new();
        for file in files {
            if file.file_name().is_some_and(|name| name == "i18n.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap();
            keys.extend(tr_keys_in_source(&text));
        }
        keys.sort();
        keys.dedup();

        let mut en: std::collections::HashSet<_> = catalog_pairs("auto.en.toml")
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        let mut zh: std::collections::HashSet<_> = catalog_pairs("auto.zh.toml")
            .into_iter()
            .map(|(key, _)| key)
            .collect();

        en.extend(
            catalog_pairs("settings.en.toml")
                .into_iter()
                .map(|(key, _)| key),
        );
        zh.extend(
            catalog_pairs("settings.zh.toml")
                .into_iter()
                .map(|(key, _)| key),
        );
        let missing_en: Vec<_> = keys.iter().filter(|key| !en.contains(*key)).collect();
        let missing_zh: Vec<_> = keys.iter().filter(|key| !zh.contains(*key)).collect();
        assert!(missing_en.is_empty(), "auto.en.toml misses {missing_en:?}");
        assert!(missing_zh.is_empty(), "auto.zh.toml misses {missing_zh:?}");
    }
}
