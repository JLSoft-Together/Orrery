use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    NotFound,
    Ambiguous,
    Timeout,
    Disabled,
    Offscreen,
    BadArgs,
    Forbidden,
    Unsupported,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 8] = [
        ErrorCode::NotFound,
        ErrorCode::Ambiguous,
        ErrorCode::Timeout,
        ErrorCode::Disabled,
        ErrorCode::Offscreen,
        ErrorCode::BadArgs,
        ErrorCode::Forbidden,
        ErrorCode::Unsupported,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::NotFound => "not_found",
            ErrorCode::Ambiguous => "ambiguous",
            ErrorCode::Timeout => "timeout",
            ErrorCode::Disabled => "disabled",
            ErrorCode::Offscreen => "offscreen",
            ErrorCode::BadArgs => "bad_args",
            ErrorCode::Forbidden => "forbidden",
            ErrorCode::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
    #[serde(rename = "timeoutMs", default)]
    pub timeout_ms: u64,
}

impl ErrorBody {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> ErrorBody {
        ErrorBody { code, message: message.into(), timeout_ms: 0 }
    }

    pub fn bad_args(message: impl Into<String>) -> ErrorBody {
        ErrorBody::new(ErrorCode::BadArgs, message)
    }

    pub fn forbidden(message: impl Into<String>) -> ErrorBody {
        ErrorBody::new(ErrorCode::Forbidden, message)
    }

    pub fn unsupported(message: impl Into<String>) -> ErrorBody {
        ErrorBody::new(ErrorCode::Unsupported, message)
    }

    pub fn timeout(message: impl Into<String>, timeout_ms: u64) -> ErrorBody {
        ErrorBody { code: ErrorCode::Timeout, message: message.into(), timeout_ms }
    }
}
