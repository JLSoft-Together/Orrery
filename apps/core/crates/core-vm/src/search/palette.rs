use serde::{Deserialize, Serialize};

use super::fuzzy::{fuzzy_filter, parse_quick_open, FilterOpts, FuzzyHit};
use crate::js::{js_space, js_trim};
use crate::settings::registry::{page_visible, SettingsEntry, SettingsEnv};
use crate::settings::search::SettingsHit;
use crate::text::fold as fold_text;

pub const GROUP_CAP: usize = 5;
pub const FILE_LIMIT: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaletteMode {
    Actions,
    Sessions,
    Files,
    Settings,
}

fn mode_of(c: char) -> Option<PaletteMode> {
    Some(match c {
        '>' => PaletteMode::Actions,
        '@' => PaletteMode::Sessions,
        '#' => PaletteMode::Files,
        ':' => PaletteMode::Settings,
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Prefix {
    pub mode: Option<PaletteMode>,
    pub text: String,
}

pub fn parse_prefix(query: &str) -> Prefix {
    let q = query.trim_start_matches(js_space);
    match q.chars().next().and_then(mode_of) {
        Some(mode) => Prefix { mode: Some(mode), text: js_trim(&q[1..]).to_string() },
        None => Prefix { mode: None, text: js_trim(query).to_string() },
    }
}

pub fn prefix_of(mode: PaletteMode) -> char {
    match mode {
        PaletteMode::Actions => '>',
        PaletteMode::Sessions => '@',
        PaletteMode::Files => '#',
        PaletteMode::Settings => ':',
    }
}

pub fn fold(s: &str) -> String {
    fold_text(s)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Searchable {
    pub label: String,
    pub exact: String,
    pub hay: String,
}

pub fn searchable(label: &str, rest: &[Option<&str>]) -> Searchable {
    let parts: Vec<&str> = std::iter::once(label).chain(rest.iter().flatten().copied()).filter(|s| !s.is_empty()).collect();
    let exact = parts.join(" ").to_lowercase();
    Searchable { label: label.to_string(), hay: fold(&exact), exact }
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

fn words(s: &str) -> Vec<String> {
    s.split(js_space).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

fn run<'a, T: AsRef<Searchable>>(items: &'a [T], ws: &[String], exact: bool) -> Vec<&'a T> {
    let norm = |s: &str| if exact { s.to_lowercase() } else { fold(s) };
    let mut scored: Vec<(&T, u8)> = Vec::new();
    for item in items {
        let s = item.as_ref();
        let field = if exact { &s.exact } else { &s.hay };
        if !ws.iter().all(|w| field.contains(w.as_str())) {
            continue;
        }
        let l = norm(&s.label);
        let score = ws.iter().map(|w| if word_start(&l, w) { 0 } else if l.contains(w.as_str()) { 1 } else { 2 }).max().unwrap_or(0);
        scored.push((item, score));
    }
    scored.sort_by_key(|(_, s)| *s);
    scored.into_iter().map(|(i, _)| i).collect()
}

impl AsRef<Searchable> for Searchable {
    fn as_ref(&self) -> &Searchable {
        self
    }
}

pub fn match_text<'a, T: AsRef<Searchable>>(items: &'a [T], text: &str) -> Vec<&'a T> {
    let lower = text.to_lowercase();
    let raw = words(&lower);
    if raw.is_empty() {
        return items.iter().collect();
    }
    if fold(text) != lower {
        let exact = run(items, &raw, true);
        if !exact.is_empty() {
            return exact;
        }
    }
    run(items, &words(&fold(text)), false)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Capped<T> {
    pub shown: Vec<T>,
    pub hidden: usize,
}

pub fn cap<T: Clone>(items: &[T], expanded: bool, limit: usize) -> Capped<T> {
    if expanded || items.len() <= limit {
        return Capped { shown: items.to_vec(), hidden: 0 };
    }
    Capped { shown: items[..limit].to_vec(), hidden: items.len() - limit }
}

pub fn list_settings(all: &[SettingsEntry], env: &SettingsEnv, t: &dyn Fn(&str) -> String) -> Vec<SettingsHit> {
    all.iter()
        .filter(|e| e.needs.as_deref().is_none_or(|n| env.has(n)) && page_visible(&e.page, env))
        .map(|e| SettingsHit { page: e.page.clone(), id: e.id.clone(), label: t(&e.label_key) })
        .collect()
}

pub fn join_path(root: &str, rel: &str) -> String {
    let sep = if root.contains('\\') { "\\" } else { "/" };
    format!("{}{}{}", root.trim_end_matches(['\\', '/']), sep, rel.split('/').collect::<Vec<_>>().join(sep))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileMatch {
    pub hits: Vec<FuzzyHit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<f64>,
}

pub fn match_files(files: &[String], text: &str, min: Option<usize>, limit: Option<usize>) -> FileMatch {
    let parsed = parse_quick_open(text);
    if parsed.query.encode_utf16().count() < min.unwrap_or(0) {
        return FileMatch { hits: Vec::new(), line: None };
    }
    let opts = FilterOpts { limit: Some(limit.unwrap_or(FILE_LIMIT)), recent: Vec::new() };
    FileMatch { hits: fuzzy_filter(files, &parsed.query, &opts), line: parsed.line }
}
