use super::HJsonApp;
use crate::error::off_thread;
use nsh_core::prelude::*;
use std::path::{Path, PathBuf};

#[cfg(test)]
use url::Url;

pub(super) fn listen(app: HJsonApp) {
    spawn(async move {
        // Linux and Windows native hosts emit command-line paths as file events.
        #[cfg(target_os = "macos")]
        open_paths(
            app,
            std::env::args_os().skip(1).map(PathBuf::from).collect(),
        )
        .await;
        loop {
            let paths = next_open_files().await;
            open_paths(app, paths).await;
        }
    });
}

async fn open_paths(app: HJsonApp, paths: Vec<PathBuf>) {
    let paths: Vec<_> = paths
        .into_iter()
        .filter(|path| is_json_path(path))
        .collect();
    if paths.is_empty() {
        return;
    }
    app.window_open.set(true);
    for path in paths {
        let result = off_thread(move || crate::document::from_file(path))
            .await
            .and_then(|result| result);
        match result {
            Ok(doc) => app.loaded(doc, None),
            Err(error) => app.error(error.message()),
        }
    }
    if let Some(window) = app.window.get_untracked() {
        window.focus();
    }
}

fn is_json_path(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

#[cfg(test)]
fn json_file_url(input: &str) -> Option<PathBuf> {
    let url = Url::parse(input).ok()?;
    if url.scheme() != "file" || url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    let path = url.to_file_path().ok()?;
    is_json_path(&path).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_paths_accept_only_json_extensions() {
        for path in ["data.json", "data.JSON", "a folder/中文.Json"] {
            assert!(is_json_path(Path::new(path)), "{path}");
        }
        for path in [
            "data.jsonc",
            "data.json5",
            "data.txt",
            "data.json.bak",
            "json",
        ] {
            assert!(!is_json_path(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn file_urls_decode_special_characters() {
        let path = std::env::temp_dir().join("a folder/中文 # 100%.JSON");
        let url = Url::from_file_path(&path).unwrap();
        assert_eq!(json_file_url(url.as_str()), Some(path));
    }

    #[test]
    fn decoded_file_urls_load_documents_and_report_file_errors() {
        let path = std::env::temp_dir().join(format!(
            "hjson-open-{}-中文 # 100%.json",
            std::process::id()
        ));
        let url = Url::from_file_path(&path).unwrap();
        let text = r#"{"opened":true}"#;
        std::fs::write(&path, text).unwrap();
        let document = crate::document::from_file(json_file_url(url.as_str()).unwrap()).unwrap();
        assert_eq!(document.kind, crate::document::SourceKind::File);
        assert_eq!(document.title, path.file_name().unwrap().to_str().unwrap());
        assert_eq!(document.text, text);
        assert_eq!(document.parsed.root["opened"], true);

        std::fs::write(&path, "invalid JSON").unwrap();
        assert!(matches!(
            crate::document::from_file(path.clone()),
            Err(crate::error::AppError::Parse(_))
        ));
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(
            crate::document::from_file(path),
            Err(crate::error::AppError::ReadFile(_))
        ));
    }

    #[test]
    fn external_urls_reject_other_types_and_remote_sources() {
        for url in [
            "https://example.com/data.json",
            "file:///tmp/data.txt",
            "file:///tmp/data.jsonc",
            "file:///tmp/data.json5",
            "file:///tmp/data.json?query",
            "file:///tmp/data.json#fragment",
            "invalid URL",
        ] {
            assert_eq!(json_file_url(url), None, "{url}");
        }
    }
}
