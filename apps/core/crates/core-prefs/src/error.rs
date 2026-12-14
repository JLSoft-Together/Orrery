use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrefsError {
    Io(String),
    Encode(String),
    Busy,
}

impl fmt::Display for PrefsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrefsError::Io(e) => write!(f, "prefs io: {e}"),
            PrefsError::Encode(e) => write!(f, "prefs encode: {e}"),
            PrefsError::Busy => write!(f, "prefs busy"),
        }
    }
}

impl std::error::Error for PrefsError {}

impl From<std::io::Error> for PrefsError {
    fn from(e: std::io::Error) -> Self {
        PrefsError::Io(e.kind().to_string())
    }
}

impl From<serde_json::Error> for PrefsError {
    fn from(e: serde_json::Error) -> Self {
        PrefsError::Encode(e.to_string())
    }
}
