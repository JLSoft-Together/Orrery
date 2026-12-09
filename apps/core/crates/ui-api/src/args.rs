use crate::error::UiError;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub trait FromArgs: Sized {
    fn from_args(args: &[Value]) -> Result<Self, UiError>;
}

impl FromArgs for () {
    fn from_args(_args: &[Value]) -> Result<Self, UiError> {
        Ok(())
    }
}

pub fn nth(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Null)
}

pub fn parse<T: DeserializeOwned>(args: &[Value], i: usize, name: &str) -> Result<T, UiError> {
    serde_json::from_value(nth(args, i).clone()).map_err(|_| UiError::invalid(&format!("arg {i} {name}")))
}

pub fn text(args: &[Value], i: usize) -> String {
    nth(args, i).as_str().unwrap_or_default().to_string()
}

pub fn count(v: &Value, key: &str) -> Option<u64> {
    let f = v.get(key)?.as_f64()?;
    (f.is_finite() && f >= 0.0 && f.fract() == 0.0 && f < 9.0e15).then_some(f as u64)
}

#[cfg(test)]
mod tests;
