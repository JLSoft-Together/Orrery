use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use super::args::Args;
use super::catalog::{Catalog, Locale};

static CATALOG: OnceLock<Catalog> = OnceLock::new();
static LOCALE: AtomicU8 = AtomicU8::new(1);
static MISSING: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(Catalog::load)
}

pub fn locale() -> Locale {
    if LOCALE.load(Ordering::Relaxed) == 0 {
        Locale::En
    } else {
        Locale::Vi
    }
}

pub fn set_locale(locale: Locale) {
    LOCALE.store(u8::from(locale == Locale::Vi), Ordering::Relaxed);
}

pub fn t(key: &str, args: &Args) -> String {
    match catalog().try_t(locale(), key, args) {
        Ok(s) => s,
        Err(e) => {
            let mut missing = MISSING.lock().unwrap_or_else(|p| p.into_inner());
            if !missing.iter().any(|k| *k == e.0) {
                missing.push(e.0.clone());
            }
            e.0
        }
    }
}

pub fn take_missing() -> Vec<String> {
    std::mem::take(&mut *MISSING.lock().unwrap_or_else(|p| p.into_inner()))
}

#[macro_export]
macro_rules! t {
    ($key:expr $(, $name:ident = $val:expr)* $(,)?) => {
        $crate::i18n::global::t($key, &$crate::i18n::Args::new()$(.set(stringify!($name), $val))*)
    };
}

#[macro_export]
macro_rules! tn {
    ($key:expr, $count:expr $(, $name:ident = $val:expr)* $(,)?) => {
        $crate::i18n::global::t($key, &$crate::i18n::Args::new()$(.set(stringify!($name), $val))*.plural($count as i64))
    };
}
