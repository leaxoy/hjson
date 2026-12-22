//! Load and validate JSON documents from the sources the application supports.
//!
//! UI code owns pickers, dialogs, clipboard access and task scheduling. Once it
//! has a path, URL or text, this module is the single boundary that reads,
//! names, trims and parses the document.

use std::{path::PathBuf, sync::Arc};

use super::SourceKind;
use crate::error::AppError;
use crate::json_model::JsonTree;
use crate::tr;
use nsh_core::prelude::fetch;

/// A fully loaded JSON document, ready to be inserted into a tab or diff side.
pub(crate) struct LoadedDocument {
    pub(crate) kind: SourceKind,
    pub(crate) title: String,
    pub(crate) text: String,
    pub(crate) url: Option<String>,
    pub(crate) parsed: Arc<JsonTree>,
}

/// Validate text whose provenance and display metadata are already known.
pub(crate) fn from_text(
    kind: SourceKind,
    title: impl Into<String>,
    text: impl Into<String>,
    url: Option<String>,
) -> Result<LoadedDocument, AppError> {
    from_parts(kind, title.into(), text.into(), url, None)
}

/// Read and validate a document from a filesystem path.
pub(crate) fn from_file(path: PathBuf) -> Result<LoadedDocument, AppError> {
    let text = std::fs::read_to_string(&path).map_err(AppError::read_file)?;
    let title = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file.json")
        .to_string();
    from_parts(SourceKind::File, title, text, None, None)
}

/// Fetch and validate a document from a URL.
pub(crate) async fn from_url(
    url: String,
    custom_title: Option<String>,
) -> Result<LoadedDocument, AppError> {
    let url = url.trim().to_string();
    if url.is_empty() {
        return Err(AppError::load(tr!("Enter a URL")));
    }
    let response = fetch(url.as_str()).await.map_err(AppError::request)?;
    if !response.ok() {
        return Err(AppError::request(format!("HTTP {}", response.status())));
    }
    let text = response.text();
    let title = import_title(&url, custom_title);
    from_parts(SourceKind::Url, title, text, Some(url), None)
}

/// Validate text read from the clipboard.
pub(crate) fn from_clipboard(
    text: impl Into<String>,
    title: impl Into<String>,
) -> Result<LoadedDocument, AppError> {
    from_text(SourceKind::Clipboard, title, text, None)
}

/// Validate text entered manually.
pub(crate) fn from_manual(
    text: impl Into<String>,
    title: impl Into<String>,
) -> Result<LoadedDocument, AppError> {
    from_text(SourceKind::Manual, title, text, None)
}

/// Load the built-in sample document.
pub(crate) fn from_sample(title: impl Into<String>) -> Result<LoadedDocument, AppError> {
    from_text(
        SourceKind::Sample,
        title,
        super::sample::TEXT.to_string(),
        None,
    )
}

/// Restore a document from session history, reusing its parsed tree when it is
/// still alive.
pub(crate) fn from_history(
    kind: SourceKind,
    title: impl Into<String>,
    text: impl Into<String>,
    url: Option<String>,
    parsed: Option<Arc<JsonTree>>,
) -> Result<LoadedDocument, AppError> {
    from_parts(kind, title.into(), text.into(), url, parsed)
}

fn from_parts(
    kind: SourceKind,
    title: String,
    text: String,
    url: Option<String>,
    parsed: Option<Arc<JsonTree>>,
) -> Result<LoadedDocument, AppError> {
    let text = text.trim().to_string();
    if text.is_empty() {
        return Err(AppError::EmptyDocument);
    }
    let parsed = match parsed {
        Some(parsed) => parsed,
        // Loading keeps the literal tree; the owning view applies the global
        // policy. No decoding work is spent when that policy is disabled.
        None => Arc::new(JsonTree::parse_literal(&text).map_err(AppError::parse)?),
    };
    Ok(LoadedDocument {
        kind,
        title,
        text,
        url,
        parsed,
    })
}

fn import_title(url: &str, custom: Option<String>) -> String {
    custom
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| url.split('/').next_back().unwrap_or("JSON").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_text_sources_preserve_literal_input_until_view_policy_is_applied() {
        let text = r#"{"payload":"{\"a\":1}"}"#;
        let expected = serde_json::json!({"payload":{"a":1}});
        for kind in [
            SourceKind::Manual,
            SourceKind::Clipboard,
            SourceKind::File,
            SourceKind::Url,
        ] {
            let doc = from_text(kind, "encoded", text, None).unwrap();
            assert_eq!(doc.text, text);
            assert!(doc.parsed.root["payload"].is_string());
            assert_eq!(doc.parsed.decoded_strings, 0);
            let expanded = doc.parsed.with_string_expansion(true);
            assert_eq!(expanded.root, expected);
            assert_eq!(expanded.with_string_expansion(false).root, doc.parsed.root);
            let restored =
                from_history(kind, "encoded", text, None, Some(doc.parsed.clone())).unwrap();
            assert!(Arc::ptr_eq(&doc.parsed, &restored.parsed));
        }
        for doc in [
            from_manual(text, "Manual input").unwrap(),
            from_clipboard(text, "Clipboard").unwrap(),
            from_history(SourceKind::Manual, "encoded", text, None, None).unwrap(),
        ] {
            assert_eq!(doc.parsed.with_string_expansion(true).root, expected);
        }
    }

    #[test]
    fn empty_input_is_safe_without_a_ui_runtime() {
        for kind in [
            SourceKind::File,
            SourceKind::Clipboard,
            SourceKind::Manual,
            SourceKind::Url,
        ] {
            let error = match from_text(kind, "empty", " \n\t ", None) {
                Ok(_) => panic!("empty input must fail"),
                Err(error) => error,
            };
            assert!(matches!(error, AppError::EmptyDocument));
            assert_eq!(error.to_string(), "parse failed: Nothing to compare");
        }
    }

    #[test]
    fn url_title_prefers_non_empty_custom_title() {
        let url = "https://example.com/default.json";
        assert_eq!(
            import_title(url, Some("  Custom tab  ".to_string())),
            "Custom tab"
        );
        assert_eq!(import_title(url, Some("  ".to_string())), "default.json");
        assert_eq!(import_title(url, None), "default.json");
    }
}
