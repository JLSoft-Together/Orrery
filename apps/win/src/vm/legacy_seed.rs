use super::prefs::Prefs;
use crate::ui::theme::ThemeId;
use core_vm::update::changelog::{PRIOR_INSTALL_KEYS, SEEN_KEY};
use std::collections::BTreeMap;
use ui_base::i18n::Locale;
use ui_base::theme::Scheme;
use ui_base::theme::start::{is_theme_id, variant_for};

pub const LOCALE: &str = "ccm.locale";
pub const THEME: &str = "ccm.theme";
pub const THEME_BASE: &str = "ccm.themeBase";
pub const THEME_FOLLOW: &str = "ccm.themeFollow";
pub const SETUP_DONE: &str = "ccm.setupDone";

pub fn legacy_theme(values: &BTreeMap<String, String>, os_dark: bool) -> Option<ThemeId> {
    let follow = values.get(THEME_FOLLOW).is_some_and(|v| v == "1");
    let base = values.get(THEME_BASE).map(String::as_str).filter(|b| is_theme_id(b));
    let id = match base {
        Some(b) if follow => variant_for(b, if os_dark { Scheme::Dark } else { Scheme::Light }),
        _ => values.get(THEME)?.as_str(),
    };
    ThemeId::parse(id)
}

pub fn prior_install(values: &BTreeMap<String, String>) -> bool {
    PRIOR_INSTALL_KEYS.iter().any(|k| values.contains_key(*k))
}

pub fn apply(prefs: &mut Prefs, values: &BTreeMap<String, String>, os_dark: bool) {
    if prefs.locale.is_none() {
        prefs.locale = values.get(LOCALE).and_then(|l| Locale::parse(l)).map(|l| l.as_str().to_owned());
    }
    if prefs.theme.is_none() {
        prefs.theme = legacy_theme(values, os_dark).map(|t| t.as_str().to_owned());
    }
    if prior_install(values) {
        prefs.onboarding.tour_done = true;
    }
    if values.contains_key(SETUP_DONE) {
        prefs.onboarding.setup_done = true;
    }
    if prefs.onboarding.whats_new_seen.is_none() {
        prefs.onboarding.whats_new_seen = values.get(SEEN_KEY).cloned();
    }
    let mut bag = prefs.ccm.clone();
    for (k, v) in values {
        bag.entry(k.clone()).or_insert_with(|| v.clone());
    }
    super::pref_defs::sanitize_bag(&mut bag);
    prefs.ccm = bag;
    prefs.onboarding = std::mem::take(&mut prefs.onboarding).sanitized();
    prefs.legacy_seeded = true;
}
