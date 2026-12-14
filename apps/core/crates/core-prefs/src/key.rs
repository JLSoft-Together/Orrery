use std::marker::PhantomData;

use serde::de::DeserializeOwned;

pub struct PrefKey<T> {
    pub key: &'static str,
    decode: fn(&str) -> Option<T>,
    _t: PhantomData<fn() -> T>,
}

impl<T> PrefKey<T> {
    pub const fn with(key: &'static str, decode: fn(&str) -> Option<T>) -> Self {
        PrefKey { key, decode, _t: PhantomData }
    }

    pub fn decode(&self, raw: &str) -> Option<T> {
        (self.decode)(raw)
    }
}

fn json_decode<T: DeserializeOwned>(raw: &str) -> Option<T> {
    serde_json::from_str(raw).ok()
}

fn text_decode(raw: &str) -> Option<String> {
    Some(raw.to_owned())
}

fn flag_decode(raw: &str) -> Option<bool> {
    match raw {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

impl<T: DeserializeOwned> PrefKey<T> {
    pub const fn json(key: &'static str) -> Self {
        PrefKey::with(key, json_decode::<T>)
    }
}

impl PrefKey<String> {
    pub const fn text(key: &'static str) -> Self {
        PrefKey::with(key, text_decode)
    }
}

impl PrefKey<bool> {
    pub const fn flag(key: &'static str) -> Self {
        PrefKey::with(key, flag_decode)
    }
}
