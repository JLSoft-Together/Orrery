use serde::{Deserialize, Serialize};

use crate::derive::resources::format_number;

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DiskEntry {
    pub path: String,
    pub name: String,
    pub size: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<f64>,
    pub dir: bool,
    pub mtime: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct DiskVolume {
    pub mount: String,
    pub label: String,
    pub fs: String,
    pub kind: String,
    pub network: bool,
    pub total: f64,
    pub free: f64,
}

const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

pub fn format_size(bytes: Option<f64>, locale: &str) -> String {
    let Some(bytes) = bytes.filter(|b| b.is_finite() && *b >= 0.0) else { return "-".into() };
    if bytes < 1024.0 {
        return format!("{} B", js_round(bytes));
    }
    let (mut v, mut u) = (bytes, 0);
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    let digits = if v >= 100.0 { 0 } else if v >= 10.0 { 1 } else { 2 };
    format!("{} {}", format_number(v, digits, locale), UNITS[u])
}

fn js_round(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}

pub fn format_duration(ms: f64) -> String {
    let s = (ms / 1000.0).floor().max(0.0) as i64;
    let (h, m, r) = (s / 3600, s % 3600 / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{r:02}") } else { format!("{m}:{r:02}") }
}

pub fn percent(part: f64, whole: f64) -> f64 {
    if whole.is_nan() || part.is_nan() || whole <= 0.0 || part <= 0.0 {
        return 0.0;
    }
    ((part / whole) * 100.0).min(100.0)
}

pub fn format_percent(part: f64, whole: f64) -> String {
    let p = percent(part, whole);
    if p == 0.0 {
        return "0%".into();
    }
    if p < 0.1 {
        return "<0.1%".into();
    }
    if p < 10.0 { format!("{}%", to_fixed1(p)) } else { format!("{}%", js_round(p)) }
}

pub fn to_fixed1(x: f64) -> String {
    let q = x * 4.0;
    if q.fract() == 0.0 && (q as i64) % 2 != 0 {
        return format!("{:.1}", ((x * 10.0) + 0.5).floor() / 10.0);
    }
    format!("{x:.1}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiskGroup {
    Dir,
    Media,
    Code,
    Archive,
    Doc,
    App,
    Other,
}

pub const DISK_GROUPS: [DiskGroup; 7] = [DiskGroup::Dir, DiskGroup::Media, DiskGroup::Code, DiskGroup::Archive, DiskGroup::Doc, DiskGroup::App, DiskGroup::Other];

pub fn group_var(group: Option<DiskGroup>) -> &'static str {
    match group {
        Some(DiskGroup::Dir) => "--ccm-cat-1",
        Some(DiskGroup::Media) => "--ccm-cat-5",
        Some(DiskGroup::Code) => "--ccm-cat-3",
        Some(DiskGroup::Archive) => "--ccm-cat-2",
        Some(DiskGroup::Doc) => "--ccm-cat-4",
        Some(DiskGroup::App) => "--ccm-cat-7",
        Some(DiskGroup::Other) => "--ccm-ink-faint",
        None => "--ccm-line-strong",
    }
}

const MEDIA: &str = "png jpg jpeg gif webp bmp svg ico heic mp4 mkv mov avi webm mp3 wav flac aac ogg m4a psd raw";
const CODE: &str = "ts tsx js jsx mjs cjs vue py rs go java kt kts swift c cc cpp h hpp cs rb php dart json yml yaml toml xml html css scss sh bat ps1 gradle lock map";
const ARCHIVE: &str = "zip rar 7z tar gz tgz bz2 xz iso img dmg vhd vhdx vmdk cab apk aab ipa";
const DOC: &str = "pdf doc docx xls xlsx ppt pptx txt md rtf csv epub log";
const APP: &str = "exe dll msi sys so dylib bin node pak dat db sqlite jar class o obj pdb";

fn ext_group(ext: &str) -> DiskGroup {
    let has = |list: &str| list.split(' ').any(|e| e == ext);
    if has(APP) {
        DiskGroup::App
    } else if has(DOC) {
        DiskGroup::Doc
    } else if has(ARCHIVE) {
        DiskGroup::Archive
    } else if has(CODE) {
        DiskGroup::Code
    } else if has(MEDIA) {
        DiskGroup::Media
    } else {
        DiskGroup::Other
    }
}

fn kind_group(kind: &str) -> Option<DiskGroup> {
    Some(match kind.to_lowercase().as_str() {
        "media" | "image" | "video" | "audio" => DiskGroup::Media,
        "code" | "source" => DiskGroup::Code,
        "archive" => DiskGroup::Archive,
        "doc" | "document" => DiskGroup::Doc,
        "app" | "binary" | "system" => DiskGroup::App,
        _ => return None,
    })
}

pub fn group_of(dir: bool, name: &str, kind: Option<&str>) -> DiskGroup {
    if dir {
        return DiskGroup::Dir;
    }
    if let Some(g) = kind.and_then(kind_group) {
        return g;
    }
    match name.rfind('.') {
        Some(dot) if dot > 0 => ext_group(&name[dot + 1..].to_lowercase()),
        _ => DiskGroup::Other,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Slice {
    pub entry: Option<DiskEntry>,
    pub size: f64,
    pub more: usize,
}

pub fn top_slices(items: &[DiskEntry], max: usize, total: f64) -> Vec<Slice> {
    let mut sorted: Vec<&DiskEntry> = items.iter().filter(|i| i.size > 0.0).collect();
    sorted.sort_by(|a, b| b.size.total_cmp(&a.size));
    let mut out: Vec<Slice> = sorted.iter().take(max).map(|e| Slice { entry: Some((*e).clone()), size: e.size, more: 0 }).collect();
    let listed: f64 = sorted.iter().map(|s| s.size).sum();
    let tail: f64 = sorted.iter().skip(max).map(|s| s.size).sum();
    let rest = tail + (total - listed).max(0.0);
    if rest > 0.0 {
        out.push(Slice { entry: None, size: rest, more: sorted.len().saturating_sub(max) });
    }
    out
}

fn trim_seps(p: &str) -> &str {
    p.trim_end_matches(['\\', '/'])
}

pub fn parent_path(path: &str) -> Option<String> {
    let trimmed = trim_seps(path);
    let i = trimmed.rfind(['\\', '/'])?;
    if i == 0 {
        return Some("/".into());
    }
    let head = &trimmed[..i];
    let b = head.as_bytes();
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return Some(format!("{head}\\"));
    }
    Some(head.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Crumb {
    pub label: String,
    pub path: String,
}

pub fn breadcrumbs(path: &str) -> Vec<Crumb> {
    if path.is_empty() {
        return Vec::new();
    }
    let b = path.as_bytes();
    let win = (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':') || path.contains('\\');
    let mut out = Vec::new();
    let mut acc = String::new();
    for (i, p) in path.split(['\\', '/']).filter(|s| !s.is_empty()).enumerate() {
        if win {
            acc = if i == 0 { format!("{p}\\") } else { format!("{}\\{p}", acc.strip_suffix('\\').unwrap_or(&acc)) };
        } else {
            acc = format!("{acc}/{p}");
        }
        out.push(Crumb { label: p.to_string(), path: acc.clone() });
    }
    if !win {
        out.insert(0, Crumb { label: "/".into(), path: "/".into() });
    }
    out
}

pub fn is_under(path: &str, root: &str) -> bool {
    let a = trim_seps(path).to_lowercase();
    let b = trim_seps(root).to_lowercase();
    a == b || a.starts_with(&format!("{b}\\")) || a.starts_with(&format!("{b}/"))
}

pub fn volume_used_pct(total: f64, free: f64) -> f64 {
    if total.is_nan() || total <= 0.0 {
        return 0.0;
    }
    (((total - free) / total) * 100.0).clamp(0.0, 100.0)
}

pub fn only_mounts(roots: &[String], mounts: &[String]) -> Vec<String> {
    let key = |p: &str| trim_seps(p).to_lowercase();
    let mut out: Vec<String> = Vec::new();
    for r in roots {
        if let Some(m) = mounts.iter().rev().find(|m| key(m) == key(r)) {
            if !out.contains(m) {
                out.push(m.clone());
            }
        }
    }
    out
}

pub fn parse_level(raw: Option<&str>) -> &'static str {
    match raw {
        Some("light") => "light",
        Some("max") => "max",
        _ => "balanced",
    }
}

pub fn parse_chart(raw: Option<&str>) -> &'static str {
    if raw == Some("sunburst") { "sunburst" } else { "treemap" }
}

pub fn parse_roots(raw: Option<&str>) -> Option<Vec<String>> {
    let v: serde_json::Value = serde_json::from_str(raw?).ok()?;
    Some(v.as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect())
}
