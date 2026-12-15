use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::js::js_space;

pub const I18N_ISSUES: [&str; 3] = ["missing", "extra", "same"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct I18nCounts {
    pub missing: u64,
    pub extra: u64,
    pub same: u64,
}

impl I18nCounts {
    fn get(&self, k: &str) -> u64 {
        match k {
            "missing" => self.missing,
            "extra" => self.extra,
            _ => self.same,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct I18nKey {
    pub key: String,
    pub file: String,
    pub line: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct I18nLocale {
    pub locale: String,
    pub files: Vec<String>,
    pub keys: u64,
    pub counts: I18nCounts,
    pub missing: Vec<I18nKey>,
    pub extra: Vec<I18nKey>,
    pub same: Vec<I18nKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl I18nLocale {
    fn list(&self, k: &str) -> &[I18nKey] {
        match k {
            "missing" => &self.missing,
            "extra" => &self.extra,
            _ => &self.same,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct I18nBase {
    pub locale: String,
    pub files: Vec<String>,
    pub keys: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct I18nSet {
    pub kind: String,
    pub dir: String,
    pub base: I18nBase,
    pub locales: Vec<I18nLocale>,
}

pub fn i18n_totals(sets: &[I18nSet]) -> I18nCounts {
    let mut out = I18nCounts::default();
    for l in sets.iter().flat_map(|s| &s.locales) {
        out.missing += l.counts.missing;
        out.extra += l.counts.extra;
        out.same += l.counts.same;
    }
    out
}

pub fn has_issues(l: &I18nLocale) -> bool {
    l.error.as_deref().is_some_and(|e| !e.is_empty()) || I18N_ISSUES.iter().any(|k| l.counts.get(k) > 0)
}

pub fn i18n_report_text(sets: &[I18nSet], labels: &BTreeMap<String, String>) -> String {
    let mut out: Vec<String> = Vec::new();
    for s in sets {
        let locales: Vec<&I18nLocale> = s.locales.iter().filter(|l| I18N_ISSUES.iter().any(|k| !l.list(k).is_empty())).collect();
        if locales.is_empty() {
            continue;
        }
        let dir = if s.dir.is_empty() { "." } else { &s.dir };
        out.push(format!("# {dir} ({}, base {})", s.kind, s.base.locale));
        for l in locales {
            out.push(format!("## {}", l.locale));
            for k in I18N_ISSUES {
                let list = l.list(k);
                if list.is_empty() {
                    continue;
                }
                out.push(format!("{} ({}):", labels.get(k).map_or("", String::as_str), l.counts.get(k)));
                out.extend(list.iter().map(|e| format!("  {}  {}:{}", e.key, e.file, e.line)));
                if l.counts.get(k) > list.len() as u64 {
                    out.push("  …".into());
                }
            }
        }
        out.push(String::new());
    }
    out.join("\n").trim_end_matches(js_space).to_string()
}
