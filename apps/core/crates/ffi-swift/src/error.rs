use std::fmt;

use host_core::facade::BootError;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum OrreryError {
    PortInUse,
    Start { reason: String },
    Config { reason: String },
    Unavailable { reason: String },
    Api { code: String, detail: Option<String> },
}

impl fmt::Display for OrreryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for OrreryError {}

impl From<BootError> for OrreryError {
    fn from(e: BootError) -> Self {
        match e {
            BootError::PortInUse => OrreryError::PortInUse,
            BootError::Start(reason) => OrreryError::Start { reason },
        }
    }
}
