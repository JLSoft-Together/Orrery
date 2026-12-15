use serde::{Deserialize, Serialize};

use crate::settings::bug_report::fmt_number;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApkGroupKind {
    Dex,
    Res,
    Arsc,
    Assets,
    Lib,
    Module,
    Meta,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SizeBy {
    Compressed,
    Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ApkSizes {
    pub compressed: f64,
    pub size: f64,
}

impl ApkSizes {
    pub fn by(&self, by: SizeBy) -> f64 {
        match by {
            SizeBy::Compressed => self.compressed,
            SizeBy::Size => self.size,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApkGroup {
    pub id: String,
    pub kind: ApkGroupKind,
    pub sub: Option<String>,
    pub compressed: f64,
    pub size: f64,
    pub files: f64,
}

impl ApkGroup {
    fn by(&self, by: SizeBy) -> f64 {
        match by {
            SizeBy::Compressed => self.compressed,
            SizeBy::Size => self.size,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApkGroupDelta {
    #[serde(default)]
    pub id: String,
    pub before: Option<ApkSizes>,
    pub after: Option<ApkSizes>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarSegment {
    pub id: String,
    pub kind: ApkGroupKind,
    pub sub: Option<String>,
    pub value: f64,
    pub pct: f64,
}

pub fn is_apk_path(p: &str) -> bool {
    let lower = p.to_ascii_lowercase();
    lower.ends_with(".apk") || lower.ends_with(".aab")
}

pub fn group_color(kind: ApkGroupKind) -> &'static str {
    match kind {
        ApkGroupKind::Dex => "bg-model-1",
        ApkGroupKind::Res => "bg-model-2",
        ApkGroupKind::Arsc => "bg-model-3",
        ApkGroupKind::Assets => "bg-model-4",
        ApkGroupKind::Lib => "bg-model-5",
        ApkGroupKind::Module => "bg-model-6",
        ApkGroupKind::Meta => "bg-model-7",
        ApkGroupKind::Other => "bg-model-8",
    }
}

pub fn bar_segments(groups: &[ApkGroup], by: SizeBy) -> Vec<BarSegment> {
    let total: f64 = groups.iter().map(|g| g.by(by)).sum();
    if total == 0.0 {
        return Vec::new();
    }
    groups
        .iter()
        .filter(|g| g.by(by) > 0.0)
        .map(|g| BarSegment { id: g.id.clone(), kind: g.kind, sub: g.sub.clone(), value: g.by(by), pct: (g.by(by) / total) * 100.0 })
        .collect()
}

fn nf(v: f64, digits: usize, locale: &str) -> String {
    if v < 0.0 {
        format!("-{}", fmt_number(-v, digits, locale))
    } else {
        fmt_number(v, digits, locale)
    }
}

pub fn fmt_size(n: f64, locale: &str) -> String {
    let abs = n.abs();
    if abs < 1024.0 {
        return format!("{} B", nf(n, 0, locale));
    }
    if abs < 1024.0 * 1024.0 {
        return format!("{} KB", nf(n / 1024.0, 1, locale));
    }
    if abs < 1024.0 * 1024.0 * 1024.0 {
        return format!("{} MB", nf(n / 1024.0 / 1024.0, 2, locale));
    }
    format!("{} GB", nf(n / 1024.0 / 1024.0 / 1024.0, 2, locale))
}

pub fn fmt_delta(n: f64, locale: &str) -> String {
    if n == 0.0 || n.is_nan() {
        return fmt_size(0.0, locale);
    }
    format!("{}{}", if n > 0.0 { "+" } else { "\u{2212}" }, fmt_size(n.abs(), locale))
}

pub fn delta_of(before: Option<&ApkSizes>, after: Option<&ApkSizes>, by: SizeBy) -> f64 {
    after.map_or(0.0, |s| s.by(by)) - before.map_or(0.0, |s| s.by(by))
}

pub fn delta_class(n: f64) -> &'static str {
    if n > 0.0 {
        "text-diff-del"
    } else if n < 0.0 {
        "text-diff-add"
    } else {
        "text-ink-faint"
    }
}

pub fn group_sort(a: &ApkGroupDelta, b: &ApkGroupDelta, by: SizeBy) -> f64 {
    delta_of(b.before.as_ref(), b.after.as_ref(), by).abs() - delta_of(a.before.as_ref(), a.after.as_ref(), by).abs()
}
