use core_vm::settings::bug_report::{BugReportItem, ItemGroup, group_items, over_limit, total_bytes};
use core_vm::text::mask_secrets;
use serde_json::{Value, json};

pub const PREVIEW: &str = "ccm:bug-report-preview";
pub const SAVE: &str = "ccm:bug-report-save";
pub const PAGE_MAX: usize = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub version: String,
    pub build: String,
    pub os: String,
    pub locale: String,
    pub prefs_dir: Option<String>,
}

pub fn diagnostics(info: &Info, home: &str, platform: &str) -> String {
    let mut lines = vec![
        format!("Orrery {} ({})", info.version, info.build),
        format!("OS: {}", info.os),
        format!("Locale: {}", info.locale),
    ];
    if let Some(d) = &info.prefs_dir {
        lines.push(format!("Prefs: {d}"));
    }
    let masked = mask_secrets(&lines.join("\n"), home, platform);
    masked.chars().take(PAGE_MAX).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub items: Vec<BugReportItem>,
    pub limit: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BugError {
    Failed,
    Cancelled,
    Io,
}

impl BugError {
    pub fn key(self) -> Option<&'static str> {
        match self {
            BugError::Cancelled => None,
            BugError::Io => Some("w6.bug.err.io"),
            BugError::Failed => Some("w6.bug.err.failed"),
        }
    }
}

pub fn parse_preview(v: &Value) -> Result<Preview, BugError> {
    if v.get("ok") != Some(&Value::Bool(true)) {
        return Err(BugError::Failed);
    }
    let items = v
        .get("items")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|i| Some(BugReportItem { name: i.get("name")?.as_str()?.to_owned(), bytes: i.get("bytes")?.as_f64()?, kind: i.get("kind")?.as_str()?.to_owned() }))
                .collect()
        })
        .unwrap_or_default();
    Ok(Preview { items, limit: v.get("limit").and_then(Value::as_f64).unwrap_or(0.0) })
}

impl Preview {
    pub fn groups(&self) -> Vec<ItemGroup> {
        group_items(&self.items)
    }

    pub fn total(&self, dumps: bool) -> f64 {
        total_bytes(&self.items, dumps)
    }

    pub fn over(&self, dumps: bool) -> bool {
        over_limit(self.total(dumps), self.limit)
    }
}

pub fn save_args(page: &str, dumps: bool) -> Vec<Value> {
    vec![json!({ "page": page, "errors": "", "dumps": dumps })]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub path: String,
    pub files: u64,
    pub cut: usize,
    pub skipped: usize,
}

pub fn parse_saved(v: &Value) -> Result<Saved, BugError> {
    if v.get("ok") != Some(&Value::Bool(true)) {
        return Err(match v.get("code").and_then(Value::as_str) {
            Some("cancel") => BugError::Cancelled,
            Some("io") => BugError::Io,
            _ => BugError::Failed,
        });
    }
    let count = |k: &str| v.get(k).and_then(Value::as_array).map_or(0, Vec::len);
    Ok(Saved { path: v.get("path").and_then(Value::as_str).unwrap_or_default().to_owned(), files: v.get("files").and_then(Value::as_f64).map_or(0, |n| n.max(0.0) as u64), cut: count("cut"), skipped: count("skipped") })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> Info {
        Info { version: "5.0.0".into(), build: "release x86_64".into(), os: "windows".into(), locale: "vi".into(), prefs_dir: Some("C:\\Users\\jin\\AppData\\Local\\orrery-win".into()) }
    }

    #[test]
    fn diagnostics_mask_secrets_and_home_and_stay_capped() {
        let mut i = info();
        i.prefs_dir = Some("C:\\Users\\jin\\x ghp_abcdefghijklmnopqrstuvwxyz0123456789".into());
        let text = diagnostics(&i, "C:\\Users\\jin", "win32");
        assert!(!text.contains("ghp_abcdefghijklmnop"), "{text}");
        assert!(!text.contains("C:\\Users\\jin"), "{text}");
        assert!(text.starts_with("Orrery 5.0.0 (release x86_64)"));
        i.prefs_dir = Some("a".repeat(PAGE_MAX * 2));
        assert!(diagnostics(&i, "", "linux").chars().count() <= PAGE_MAX);
    }

    #[test]
    fn preview_groups_and_limits() {
        let v = json!({"ok": true, "limit": 1000.0, "items": [
            {"name": "a.log", "bytes": 600.0, "kind": "log"},
            {"name": "c.dmp", "bytes": 700.0, "kind": "dump"},
            {"name": "bad"}
        ]});
        let p = parse_preview(&v).unwrap();
        assert_eq!(p.items.len(), 2);
        assert_eq!(p.groups().len(), 2);
        assert!(!p.over(false));
        assert!(p.over(true));
        assert_eq!(parse_preview(&json!({"ok": false})), Err(BugError::Failed));
    }

    #[test]
    fn save_args_carry_masked_page_and_dump_flag() {
        assert_eq!(save_args("p", true), vec![json!({"page": "p", "errors": "", "dumps": true})]);
    }

    #[test]
    fn saved_parses_all_outcomes() {
        let ok = parse_saved(&json!({"ok": true, "path": "C:\\r.zip", "files": 3.0, "cut": ["a"], "skipped": []})).unwrap();
        assert_eq!(ok, Saved { path: "C:\\r.zip".into(), files: 3, cut: 1, skipped: 0 });
        assert_eq!(parse_saved(&json!({"ok": false, "code": "cancel"})), Err(BugError::Cancelled));
        assert_eq!(BugError::Cancelled.key(), None);
        assert_eq!(parse_saved(&json!({"ok": false, "code": "io"})), Err(BugError::Io));
        assert_eq!(parse_saved(&json!({"ok": false})), Err(BugError::Failed));
    }
}
