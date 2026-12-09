use std::collections::HashMap;
use std::fmt;

use serde_json::Value;

use super::args::Args;
use super::parse::{Message, ParseError};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    Vi,
}

impl Locale {
    pub fn as_str(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Vi => "vi",
        }
    }

    pub fn parse(s: &str) -> Option<Locale> {
        match s {
            "en" => Some(Locale::En),
            "vi" => Some(Locale::Vi),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingKey(pub String);

impl fmt::Display for MissingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing i18n key {}", self.0)
    }
}

impl std::error::Error for MissingKey {}

#[derive(Debug)]
pub enum LoadError {
    Json(serde_json::Error),
    NotFlat(String),
    Parse { key: String, error: ParseError },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Json(e) => write!(f, "invalid i18n json: {e}"),
            LoadError::NotFlat(k) => write!(f, "i18n value is not a string: {k}"),
            LoadError::Parse { key, error } => write!(f, "i18n message {key}: {error}"),
        }
    }
}

impl std::error::Error for LoadError {}

type Table = HashMap<Box<str>, Message>;

#[derive(Debug, Default)]
pub struct Catalog {
    en: Table,
    vi: Table,
}

fn table(sources: &[&str]) -> Result<Table, LoadError> {
    let mut out = Table::new();
    for src in sources {
        let Value::Object(map) = serde_json::from_str(src).map_err(LoadError::Json)? else {
            return Err(LoadError::NotFlat(String::new()));
        };
        for (key, v) in map {
            let Value::String(s) = v else { return Err(LoadError::NotFlat(key)) };
            let msg = Message::parse(&s).map_err(|error| LoadError::Parse { key: key.clone(), error })?;
            out.insert(key.into_boxed_str(), msg);
        }
    }
    Ok(out)
}

impl Catalog {
    pub fn from_json(en: &[&str], vi: &[&str]) -> Result<Catalog, LoadError> {
        Ok(Catalog { en: table(en)?, vi: table(vi)? })
    }

    pub fn load() -> Catalog {
        Catalog::from_json(
            &[include_str!("../../i18n/en.json"), include_str!("../../i18n/extra/en.json")],
            &[include_str!("../../i18n/vi.json"), include_str!("../../i18n/extra/vi.json")],
        )
        .expect("embedded i18n json is validated by tests")
    }

    fn table(&self, locale: Locale) -> &Table {
        match locale {
            Locale::En => &self.en,
            Locale::Vi => &self.vi,
        }
    }

    pub fn get(&self, locale: Locale, key: &str) -> Option<&Message> {
        self.table(locale).get(key)
    }

    pub fn keys(&self, locale: Locale) -> impl Iterator<Item = &str> {
        self.table(locale).keys().map(|k| &**k)
    }

    pub fn len(&self, locale: Locale) -> usize {
        self.table(locale).len()
    }

    pub fn is_empty(&self) -> bool {
        self.en.is_empty() && self.vi.is_empty()
    }

    pub fn try_t(&self, locale: Locale, key: &str, args: &Args) -> Result<String, MissingKey> {
        self.get(locale, key)
            .or_else(|| self.get(Locale::En, key))
            .map(|m| m.render(args))
            .ok_or_else(|| MissingKey(key.to_string()))
    }

    pub fn t(&self, locale: Locale, key: &str, args: &Args) -> String {
        self.try_t(locale, key, args).unwrap_or_else(|_| key.to_string())
    }
}
