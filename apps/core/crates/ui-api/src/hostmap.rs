use crate::error::{ErrorCode, UiError};
use core_desk::DeskError;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub fn from_desk(e: DeskError) -> UiError {
    match e {
        DeskError::UnknownChannel(c) => UiError::with_detail(ErrorCode::NotFound, &c),
        DeskError::Host(m) | DeskError::Failed(m) => UiError::failed(&m),
    }
}

pub fn typed<T: DeserializeOwned>(v: Value, what: &str) -> Result<T, UiError> {
    serde_json::from_value(v).map_err(|_| UiError::failed(what))
}
