use super::Scheme;

pub const THEME_MIGRATION: &str = "4.1-v108";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeMeta {
    pub id: &'static str,
    pub mode: Scheme,
    pub pair: Option<&'static str>,
    pub legacy: bool,
    pub is_default: bool,
    pub stars: bool,
}

const fn meta(id: &'static str, mode: Scheme, pair: Option<&'static str>, legacy: bool, is_default: bool, stars: bool) -> ThemeMeta {
    ThemeMeta { id, mode, pair, legacy, is_default, stars }
}

use Scheme::{Dark, Light};

pub const THEMES: [ThemeMeta; 18] = [
    meta("orrery-light", Light, Some("galaxy"), false, true, false),
    meta("galaxy", Dark, Some("orrery-light"), false, true, true),
    meta("orrery-dark", Dark, None, false, false, false),
    meta("light", Light, Some("dark"), true, false, false),
    meta("xcode-light", Light, Some("xcode-dark"), true, false, false),
    meta("github-light", Light, Some("github-dark"), true, false, false),
    meta("solarized-light", Light, Some("solarized-dark"), true, false, false),
    meta("islands-light", Light, Some("islands-dark"), true, false, false),
    meta("dark", Dark, Some("light"), true, false, false),
    meta("xcode-dark", Dark, Some("xcode-light"), true, false, false),
    meta("github-dark", Dark, Some("github-light"), true, false, false),
    meta("solarized-dark", Dark, Some("solarized-light"), true, false, false),
    meta("islands-dark", Dark, Some("islands-light"), true, false, false),
    meta("monokai", Dark, None, true, false, false),
    meta("dracula", Dark, None, true, false, false),
    meta("material", Dark, None, true, false, false),
    meta("one-dark", Dark, None, true, false, false),
    meta("console", Dark, None, true, false, false),
];

pub fn is_theme_id(id: &str) -> bool {
    THEMES.iter().any(|t| t.id == id)
}

pub fn theme_meta(id: &str) -> &'static ThemeMeta {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

pub fn mode_of(id: &str) -> Scheme {
    theme_meta(id).mode
}

pub fn has_stars(id: &str) -> bool {
    theme_meta(id).stars
}

pub fn default_theme(prefers_light: bool) -> &'static str {
    if prefers_light {
        "orrery-light"
    } else {
        "galaxy"
    }
}

pub fn variant_for(id: &str, mode: Scheme) -> &'static str {
    let th = theme_meta(id);
    if th.mode == mode {
        th.id
    } else {
        th.pair.unwrap_or_else(|| default_theme(mode.is_light()))
    }
}

pub fn toggle_target(id: &str) -> &'static str {
    let th = theme_meta(id);
    th.pair.unwrap_or_else(|| default_theme(!th.mode.is_light()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartTheme {
    pub theme: &'static str,
    pub migrate: bool,
}

pub fn start_theme(stored: Option<&str>, migration: Option<&str>, prefers_light: bool) -> StartTheme {
    let theme = match stored {
        Some(id) if is_theme_id(id) => theme_meta(id).id,
        _ => default_theme(prefers_light),
    };
    StartTheme { theme, migrate: migration != Some(THEME_MIGRATION) }
}
