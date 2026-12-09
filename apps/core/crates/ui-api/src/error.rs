use core_desk::DeskError;
use serde::{Deserialize, Serialize};
use std::fmt;

pub const MAX_DETAIL: usize = 200;

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    Denied,
    NotFound,
    Busy,
    Cancelled,
    Invalid,
    Failed,
    #[serde(other)]
    Unknown,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Denied => "denied",
            ErrorCode::NotFound => "notFound",
            ErrorCode::Busy => "busy",
            ErrorCode::Cancelled => "cancelled",
            ErrorCode::Invalid => "invalid",
            ErrorCode::Failed => "failed",
            ErrorCode::Unknown => "unknown",
        }
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiError {
    pub code: ErrorCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub detail: Option<String>,
}

pub type ApiError = UiError;

impl UiError {
    pub fn new(code: ErrorCode) -> Self {
        UiError { code, detail: None }
    }

    pub fn with_detail(code: ErrorCode, detail: &str) -> Self {
        let clean = scrub(detail);
        UiError { code, detail: (!clean.is_empty()).then_some(clean) }
    }

    pub fn invalid(detail: &str) -> Self {
        UiError::with_detail(ErrorCode::Invalid, detail)
    }

    pub fn failed(detail: &str) -> Self {
        UiError::with_detail(ErrorCode::Failed, detail)
    }
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.detail {
            Some(d) => write!(f, "{}: {d}", self.code.as_str()),
            None => f.write_str(self.code.as_str()),
        }
    }
}

impl std::error::Error for UiError {}

impl From<UiError> for DeskError {
    fn from(e: UiError) -> Self {
        DeskError::Failed(e.code.as_str().to_string())
    }
}

fn is_path_start(s: &str) -> bool {
    let b = s.as_bytes();
    let unix = b.first() == Some(&b'/') && b.len() > 1;
    let drive = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/');
    let unc = s.starts_with("\\\\");
    let home = s.starts_with("~/") || s.starts_with("~\\");
    unix || drive || unc || home
}

fn scrub_token(token: &str) -> String {
    let core = token.trim_matches(|c: char| matches!(c, '"' | '\'' | '(' | ')' | '[' | ']' | ',' | ';' | '`'));
    if is_path_start(core) {
        return "<path>".to_string();
    }
    if let Some((key, _)) = core.split_once('=') {
        if !key.is_empty() && key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
            return format!("{key}=<redacted>");
        }
    }
    token.to_string()
}

pub fn scrub(detail: &str) -> String {
    let joined = detail.split_whitespace().map(scrub_token).collect::<Vec<_>>().join(" ");
    joined.chars().take(MAX_DETAIL).collect()
}

#[cfg(test)]
mod tests;
