use serde::{Deserialize, Serialize};

const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

fn group_digits(int: &str) -> String {
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn count_text(count: f64) -> String {
    if count.is_finite() { format!("{}", count.max(0.0).round() as u64) } else { "0".into() }
}

pub fn format_size(bytes: Option<f64>) -> String {
    let Some(bytes) = bytes.filter(|b| b.is_finite() && *b >= 0.0) else { return "-".into() };
    if bytes < 1024.0 {
        return format!("{} B", bytes.round() as u64);
    }
    let (mut v, mut u) = (bytes, 0);
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    let digits = if v >= 100.0 {
        0
    } else if v >= 10.0 {
        1
    } else {
        2
    };
    let fixed = format!("{v:.digits$}");
    let (int, frac) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let frac = frac.trim_end_matches('0');
    let num = if frac.is_empty() { group_digits(int) } else { format!("{}.{frac}", group_digits(int)) };
    format!("{num} {}", UNITS[u])
}

pub fn format_duration(ms: f64) -> String {
    let s = (ms / 1000.0).floor().max(0.0) as u64;
    let (h, m, r) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{r:02}") } else { format!("{m}:{r:02}") }
}

pub fn percent(part: f64, whole: f64) -> f64 {
    let valid = whole > 0.0 && part > 0.0;
    if valid { (part / whole * 100.0).min(100.0) } else { 0.0 }
}

pub fn format_percent(part: f64, whole: f64) -> String {
    let p = percent(part, whole);
    if p == 0.0 {
        "0%".into()
    } else if p < 0.1 {
        "<0.1%".into()
    } else if p < 10.0 {
        format!("{p:.1}%")
    } else {
        format!("{}%", p.round() as u64)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskGroup {
    Dir,
    Media,
    Code,
    Archive,
    Doc,
    App,
    Other,
}

const EXT_GROUPS: [(DiskGroup, &str); 5] = [
    (DiskGroup::Media, "png jpg jpeg gif webp bmp svg ico heic mp4 mkv mov avi webm mp3 wav flac aac ogg m4a psd raw"),
    (DiskGroup::Code, "ts tsx js jsx mjs cjs vue py rs go java kt kts swift c cc cpp h hpp cs rb php dart json yml yaml toml xml html css scss sh bat ps1 gradle lock map"),
    (DiskGroup::Archive, "zip rar 7z tar gz tgz bz2 xz iso img dmg vhd vhdx vmdk cab apk aab ipa"),
    (DiskGroup::Doc, "pdf doc docx xls xlsx ppt pptx txt md rtf csv epub log"),
    (DiskGroup::App, "exe dll msi sys so dylib bin node pak dat db sqlite jar class o obj pdb"),
];

fn kind_group(kind: &str) -> Option<DiskGroup> {
    Some(match kind {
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
    if let Some(g) = kind.and_then(|k| kind_group(&k.to_lowercase())) {
        return g;
    }
    match name.rfind('.') {
        Some(dot) if dot > 0 => {
            let ext = name[dot + 1..].to_lowercase();
            EXT_GROUPS.iter().find(|(_, list)| list.split(' ').any(|e| e == ext)).map_or(DiskGroup::Other, |(g, _)| *g)
        }
        _ => DiskGroup::Other,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskEntry {
    pub path: String,
    pub name: String,
    pub size: f64,
    pub dir: bool,
    pub mtime: f64,
    pub cloud: bool,
    pub kind: Option<String>,
}

impl DiskEntry {
    pub fn group(&self) -> DiskGroup {
        group_of(self.dir, &self.name, self.kind.as_deref())
    }
}

pub fn sort_by_size_desc(items: &mut [DiskEntry]) {
    items.sort_by(|a, b| b.size.total_cmp(&a.size).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
}

pub fn sort_by_name(items: &mut [DiskEntry]) {
    items.sort_by_key(|e| e.name.to_lowercase());
}

fn trim_seps(p: &str) -> &str {
    p.trim_end_matches(['/', '\\'])
}

fn is_drive(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

pub fn parent_path(path: &str) -> Option<String> {
    let t = trim_seps(path);
    let i = t.rfind(['/', '\\'])?;
    if i == 0 {
        return Some("/".into());
    }
    let head = &t[..i];
    Some(if is_drive(head) { format!("{head}\\") } else { head.to_owned() })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crumb {
    pub label: String,
    pub path: String,
}

pub fn breadcrumbs(path: &str) -> Vec<Crumb> {
    if path.is_empty() {
        return Vec::new();
    }
    let win = path.contains('\\') || path.as_bytes().get(1) == Some(&b':') && path.as_bytes()[0].is_ascii_alphabetic();
    let mut out = Vec::new();
    let mut acc = String::new();
    for (i, p) in path.split(['/', '\\']).filter(|s| !s.is_empty()).enumerate() {
        acc = if win && i == 0 {
            format!("{p}\\")
        } else if win {
            format!("{}\\{p}", acc.trim_end_matches('\\'))
        } else {
            format!("{acc}/{p}")
        };
        out.push(Crumb { label: p.to_owned(), path: acc.clone() });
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

pub fn short_path(p: &str, max: usize) -> String {
    let chars: Vec<char> = p.chars().collect();
    if chars.len() <= max {
        return p.to_owned();
    }
    let keep = max.saturating_sub(3);
    let head = (keep as f64 * 0.4).ceil() as usize;
    let tail = keep - head;
    format!("{}...{}", chars[..head].iter().collect::<String>(), chars[chars.len() - tail..].iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, size: f64, dir: bool) -> DiskEntry {
        DiskEntry { path: format!("/x/{name}"), name: name.into(), size, dir, ..Default::default() }
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(format_size(None), "-");
        assert_eq!(format_size(Some(-1.0)), "-");
        assert_eq!(format_size(Some(512.0)), "512 B");
        assert_eq!(format_size(Some(1536.0)), "1.5 KB");
        assert_eq!(format_size(Some(1024.0 * 1024.0)), "1 MB");
        assert_eq!(format_size(Some(1024.0 * 1024.0 * 25.0)), "25 MB");
        assert_eq!(format_size(Some(1024.0 * 1023.0 * 1.0)), "1,023 KB");
        assert_eq!(format_size(Some(1024f64.powi(4) * 2.5)), "2.5 TB");
    }

    #[test]
    fn formats_duration_and_percent() {
        assert_eq!(format_duration(65_000.0), "1:05");
        assert_eq!(format_duration(3_725_000.0), "1:02:05");
        assert_eq!(format_percent(0.0, 10.0), "0%");
        assert_eq!(format_percent(1.0, 10_000.0), "<0.1%");
        assert_eq!(format_percent(1.0, 10.0), "10%");
        assert_eq!(format_percent(5.0, 100.0), "5.0%");
        assert_eq!(percent(20.0, 10.0), 100.0);
    }

    #[test]
    fn groups_by_kind_then_extension() {
        assert_eq!(group_of(true, "a.png", None), DiskGroup::Dir);
        assert_eq!(group_of(false, "a.PNG", None), DiskGroup::Media);
        assert_eq!(group_of(false, "a.rs", None), DiskGroup::Code);
        assert_eq!(group_of(false, "a.zip", Some("other")), DiskGroup::Archive);
        assert_eq!(group_of(false, "a.bin", Some("Document")), DiskGroup::Doc);
        assert_eq!(group_of(false, ".gitignore", None), DiskGroup::Other);
        assert_eq!(group_of(false, "noext", None), DiskGroup::Other);
        assert_eq!(group_of(false, "x.exe", None), DiskGroup::App);
    }

    #[test]
    fn sorts_entries() {
        let mut v = vec![entry("b", 1.0, false), entry("a", 5.0, false), entry("C", 5.0, true)];
        sort_by_size_desc(&mut v);
        assert_eq!(v.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["a", "C", "b"]);
        sort_by_name(&mut v);
        assert_eq!(v.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["a", "b", "C"]);
    }

    #[test]
    fn splits_paths_for_both_separators() {
        let c = breadcrumbs("C:\\Users\\jin");
        assert_eq!(c.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), vec!["C:\\", "C:\\Users", "C:\\Users\\jin"]);
        let u = breadcrumbs("/usr/lib");
        assert_eq!(u.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), vec!["/", "/usr", "/usr/lib"]);
        assert!(breadcrumbs("").is_empty());
        assert_eq!(breadcrumbs("D:/a/b")[1].path, "D:\\a");
    }

    #[test]
    fn finds_parents_and_containment() {
        assert_eq!(parent_path("C:\\Users\\jin\\"), Some("C:\\Users".into()));
        assert_eq!(parent_path("C:\\Users"), Some("C:\\".into()));
        assert_eq!(parent_path("/usr"), Some("/".into()));
        assert_eq!(parent_path("usr"), None);
        assert!(is_under("C:\\Users\\jin", "c:\\users"));
        assert!(!is_under("C:\\Users2", "C:\\Users"));
        assert!(is_under("/a/b/", "/a/b"));
    }

    #[test]
    fn shortens_paths() {
        let s = short_path(&"a".repeat(100), 20);
        assert_eq!(s.chars().count(), 20);
        assert!(s.contains("..."));
        assert_eq!(short_path("abc", 20), "abc");
    }
}
