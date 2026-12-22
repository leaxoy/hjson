use super::{Appearance, Settings};

use nsh_core::prelude::*;
use std::path::{Path, PathBuf};

/// The settings file in NSH's data directory for the app; `None` off the
/// engine thread.
fn config_path() -> Option<PathBuf> {
    nsh_core::data_dir().map(|dir| dir.join("settings.json"))
}

/// Where the settings were kept before they moved into NSH's data directory.
fn legacy_config_path() -> Option<PathBuf> {
    let env = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let base = if cfg!(target_os = "macos") {
        env("HOME").map(|home| home.join("Library/Application Support"))
    } else if cfg!(target_os = "windows") {
        env("APPDATA")
    } else {
        env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|home| home.join(".config")))
    }?;
    Some(base.join("hjson").join("settings.json"))
}

fn read_settings(path: &Path) -> Option<Settings> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Settings>(&text).ok()
}

pub(crate) fn settings() -> Signal<Settings> {
    global::<Settings>()
}

pub(crate) fn init() {
    let path = config_path();
    // A user who has not saved settings since the move keeps the old ones.
    let legacy = path
        .as_ref()
        .is_none_or(|path| !path.exists())
        .then(legacy_config_path)
        .flatten();
    let s = path
        .as_deref()
        .and_then(read_settings)
        .or_else(|| legacy.as_deref().and_then(read_settings))
        .unwrap_or_default();
    settings().set(s);
    // Only the language preference changes locale; rendering never writes it.
    effect(move || {
        settings().with(|s| s.language).apply();
    });
    effect(move || {
        settings().with(|s| {
            set_color_scheme(match s.appearance {
                Appearance::System => nsh_core::platform::Appearance::System,
                Appearance::Light => nsh_core::platform::Appearance::Light,
                Appearance::Dark => nsh_core::platform::Appearance::Dark,
            });
        });
    });
}

pub(crate) fn update_settings(f: impl FnOnce(&mut Settings)) {
    let s = settings();
    s.update(f);
    use std::sync::atomic::{AtomicU64, Ordering};
    static REVISION: AtomicU64 = AtomicU64::new(0);
    static WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let value = s.get_untracked();
    // Resolved here: the data directory is unknown off the engine thread.
    let Some(path) = config_path() else {
        return;
    };
    let revision = REVISION.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        let _guard = WRITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        if revision != REVISION.load(Ordering::SeqCst) {
            return;
        }
        let result = (move || -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let pending = path.with_extension("json.pending");
            std::fs::write(&pending, serde_json::to_vec_pretty(&value)?)?;
            std::fs::rename(pending, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save settings: {error}");
        }
    });
}

pub(crate) fn zoom_in() {
    update_settings(Settings::zoom_in);
}

pub(crate) fn zoom_out() {
    update_settings(Settings::zoom_out);
}

pub(crate) fn reset_zoom() {
    update_settings(|s| s.zoom = 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_settings_are_found_and_read() {
        let legacy = legacy_config_path().unwrap();
        assert!(legacy.is_absolute());
        assert!(legacy.ends_with("hjson/settings.json"));

        let path = std::env::temp_dir().join(format!("hjson-settings-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"zoom":1.5}"#).unwrap();
        let settings = read_settings(&path).unwrap();
        assert_eq!(settings.zoom, 1.5);
        std::fs::remove_file(&path).unwrap();
    }
}
