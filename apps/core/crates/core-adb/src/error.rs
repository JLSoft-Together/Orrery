use crate::proto::{ErrorCode, ProtoError};

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum AdbError {
    #[error("device not found: {0}")]
    NoDevice(String),
    #[error("io: {0}")]
    Io(String),
    #[error("adb server is not running: {0}")]
    ServerDown(String),
    #[error("adb protocol: {0}")]
    Protocol(String),
    #[error("adb: {0}")]
    Fail(String),
    #[error("timeout: {0}")]
    Timeout(String),
}

impl From<std::io::Error> for AdbError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum AgentError {
    #[error("agent connection closed")]
    Closed,
    #[error("agent request not sent: {0}")]
    NotSent(String),
    #[error("agent timeout: {0}")]
    Timeout(String),
    #[error("agent protocol: {0}")]
    Proto(#[from] ProtoError),
    #[error("agent {code:?}: {msg}")]
    Remote { code: ErrorCode, msg: String },
    #[error("agent reply tag {got:#04x} for request {want:#04x}")]
    UnexpectedReply { want: u8, got: u8 },
    #[error(transparent)]
    Adb(#[from] AdbError),
    #[error("agent deploy: {0}")]
    Deploy(String),
}

impl AgentError {
    pub fn not_sent(reason: impl std::fmt::Display) -> Self {
        Self::NotSent(reason.to_string())
    }

    pub fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Remote { code, .. } => Some(*code),
            _ => None,
        }
    }

    pub fn is_unsupported(&self) -> bool {
        matches!(self.code(), Some(ErrorCode::Unsupported | ErrorCode::UnknownTag))
    }

    pub fn is_unauthorized(&self) -> bool {
        matches!(self.code(), Some(ErrorCode::Unauthorized))
    }

    pub fn is_not_sent(&self) -> bool {
        matches!(self, Self::NotSent(_))
    }

    pub fn may_fallback(&self) -> bool {
        self.is_not_sent() || self.is_unsupported()
    }
}
