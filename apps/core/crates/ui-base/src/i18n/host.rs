use super::args::Args;
use super::catalog::{Catalog, Locale, MissingKey};
use super::global;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Win,
    Other,
}

impl Platform {
    pub fn current() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::Mac
        } else if cfg!(target_os = "windows") {
            Platform::Win
        } else {
            Platform::Other
        }
    }

    pub fn suffix(self) -> Option<&'static str> {
        match self {
            Platform::Mac => Some("mac"),
            Platform::Win => Some("win"),
            Platform::Other => None,
        }
    }
}

impl Catalog {
    pub fn try_t_for(&self, locale: Locale, platform: Platform, key: &str, args: &Args) -> Result<String, MissingKey> {
        if let Some(suffix) = platform.suffix() {
            let specific = format!("{key}.{suffix}");
            if self.get(locale, &specific).is_some() || self.get(Locale::En, &specific).is_some() {
                return self.try_t(locale, &specific, args);
            }
        }
        self.try_t(locale, key, args)
    }
}

pub fn host_t(locale: Locale, key: &str, args: &Args) -> String {
    host_t_for(locale, Platform::current(), key, args)
}

pub fn host_t_for(locale: Locale, platform: Platform, key: &str, args: &Args) -> String {
    global::catalog().try_t_for(locale, platform, key, args).unwrap_or_else(|e| e.0)
}

pub fn host_text(locale: Locale, key: &str) -> String {
    host_t(locale, key, &Args::new())
}
