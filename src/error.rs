use crate::tr;

#[derive(Clone, Debug)]
pub(crate) enum AppError {
    Message(String),
    // Keep background parsing independent of NSH's UI runtime.
    EmptyDocument,
    ReadFile(String),
    OpenFile(String),
    Request(String),
    Parse(String),
    Save(String),
    Load(String),
}

impl AppError {
    pub(crate) fn plain(err: impl ToString) -> Self {
        Self::Message(err.to_string())
    }

    pub(crate) fn read_file(err: impl ToString) -> Self {
        Self::ReadFile(err.to_string())
    }

    pub(crate) fn open_file(err: impl ToString) -> Self {
        Self::OpenFile(err.to_string())
    }

    pub(crate) fn request(err: impl ToString) -> Self {
        Self::Request(err.to_string())
    }

    pub(crate) fn parse(err: impl ToString) -> Self {
        Self::Parse(err.to_string())
    }

    pub(crate) fn save(err: impl ToString) -> Self {
        Self::Save(err.to_string())
    }

    pub(crate) fn load(err: impl ToString) -> Self {
        Self::Load(err.to_string())
    }

    pub(crate) fn message(&self) -> String {
        match self {
            Self::EmptyDocument => {
                tr!("Parse failed: %{err}", err = tr!("Nothing to compare")).to_string()
            }
            Self::Message(err) => err.clone(),
            Self::ReadFile(err) => tr!("Could not read file: %{err}", err = err).to_string(),
            Self::OpenFile(err) => tr!("Could not open file: %{err}", err = err).to_string(),
            Self::Request(err) => tr!("Request failed: %{err}", err = err).to_string(),
            Self::Parse(err) => tr!("Parse failed: %{err}", err = err).to_string(),
            Self::Save(err) => tr!("Save failed: %{err}", err = err).to_string(),
            Self::Load(err) => tr!("Load failed: %{err}", err = err).to_string(),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Self::EmptyDocument => "parse",
            Self::Message(_) => "message",
            Self::ReadFile(_) => "read file",
            Self::OpenFile(_) => "open file",
            Self::Request(_) => "request",
            Self::Parse(_) => "parse",
            Self::Save(_) => "save",
            Self::Load(_) => "load",
        }
    }

    fn detail(&self) -> &str {
        match self {
            Self::EmptyDocument => "Nothing to compare",
            Self::Message(err)
            | Self::ReadFile(err)
            | Self::OpenFile(err)
            | Self::Request(err)
            | Self::Parse(err)
            | Self::Save(err)
            | Self::Load(err) => err,
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if matches!(self, Self::Message(_)) {
            f.write_str(self.detail())
        } else {
            write!(f, "{} failed: {}", self.kind(), self.detail())
        }
    }
}

impl std::error::Error for AppError {}

/// Runs `work` off the UI thread on NSH's blocking pool. A task that panics
/// or is cancelled is reported as a plain error.
pub(crate) async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    nsh_core::prelude::blocking(work)
        .await
        .map_err(AppError::plain)
}
