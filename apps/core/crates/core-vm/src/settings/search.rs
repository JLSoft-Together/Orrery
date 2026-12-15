use serde::{Deserialize, Serialize};

use super::registry::{page_visible, SettingsEntry, SettingsEnv};
use crate::js::js_space;
use crate::text::strip_marks;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsHit {
    pub page: String,
    pub id: String,
    pub label: String,
}

pub fn settings_fold(s: &str) -> String {
    strip_marks(s).replace('đ', "d").to_lowercase()
}

fn words(s: &str) -> Vec<String> {
    s.split(js_space).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

fn word_start(hay: &str, w: &str) -> bool {
    let mut from = 0;
    while let Some(off) = hay[from..].find(w) {
        let i = from + off;
        match hay[..i].chars().next_back() {
            None => return true,
            Some(c) if !c.is_alphanumeric() => return true,
            _ => {}
        }
        from = i + hay[i..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

fn run(all: &[SettingsEntry], env: &SettingsEnv, t: &dyn Fn(&str) -> String, norm: &dyn Fn(&str) -> String, ws: &[String]) -> Vec<SettingsHit> {
    let mut scored: Vec<(SettingsHit, u8)> = Vec::new();
    for e in all {
        if e.needs.as_deref().is_some_and(|n| !env.has(n)) || !page_visible(&e.page, env) {
            continue;
        }
        let label = t(&e.label_key);
        let l = norm(&label);
        let hint = e.hint_key.as_deref().map(|h| norm(&t(h))).unwrap_or_default();
        let hay = format!("{l} {hint}");
        if !ws.iter().all(|w| hay.contains(w.as_str())) {
            continue;
        }
        let score = ws.iter().map(|w| if word_start(&l, w) { 0 } else if l.contains(w.as_str()) { 1 } else { 2 }).max().unwrap_or(0);
        scored.push((SettingsHit { page: e.page.clone(), id: e.id.clone(), label }, score));
    }
    scored.sort_by_key(|(_, s)| *s);
    scored.into_iter().map(|(h, _)| h).collect()
}

pub fn search_settings(query: &str, all: &[SettingsEntry], env: &SettingsEnv, t: &dyn Fn(&str) -> String) -> Vec<SettingsHit> {
    let lower = query.to_lowercase();
    let raw = words(&lower);
    if raw.is_empty() {
        return Vec::new();
    }
    let folded = settings_fold(query);
    if folded != lower {
        let exact = run(all, env, t, &|s| s.to_lowercase(), &raw);
        if !exact.is_empty() {
            return exact;
        }
    }
    run(all, env, t, &settings_fold, &words(&folded))
}
