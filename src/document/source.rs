use crate::tr;
use nsh_core::prelude::SharedString;

/// A document's provenance, preserved across reloads and history.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SourceKind {
    Url,
    File,
    Clipboard,
    Manual,
    Sample,
}

impl SourceKind {
    pub fn label(self) -> SharedString {
        match self {
            Self::Url => "URL".into(),
            Self::File => tr!("File"),
            Self::Clipboard => tr!("Clipboard"),
            Self::Manual => tr!("Manual input"),
            Self::Sample => tr!("Sample"),
        }
    }

    pub fn default_title(self) -> SharedString {
        match self {
            Self::Clipboard => tr!("Clipboard content"),
            Self::Manual => tr!("Manual input"),
            Self::Sample => tr!("Sample JSON"),
            Self::Url | Self::File => "JSON".into(),
        }
    }
}
