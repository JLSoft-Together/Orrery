use super::disk_fmt::DiskEntry;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskVolume {
    pub mount: String,
    pub label: String,
    pub fs: String,
    pub kind: String,
    pub network: bool,
    pub total: f64,
    pub free: f64,
}

impl DiskVolume {
    pub fn used_pct(&self) -> f64 {
        let valid = self.total > 0.0;
        if valid { ((self.total - self.free) / self.total * 100.0).clamp(0.0, 100.0) } else { 0.0 }
    }

    pub fn fast_scan_drive(&self) -> Option<char> {
        if self.network || self.fs != "NTFS" || (self.kind != "fixed" && self.kind != "removable") {
            return None;
        }
        let b = self.mount.as_bytes();
        let ok = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b.len() == 2 || (b.len() == 3 && (b[2] == b'\\' || b[2] == b'/')));
        ok.then(|| (b[0] as char).to_ascii_uppercase())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskChildren {
    pub path: String,
    pub size: f64,
    pub total: f64,
    pub items: Vec<DiskEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskSearchResult {
    pub total: f64,
    pub ms: f64,
    pub items: Vec<DiskEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskStatus {
    pub scanning: bool,
    pub paused: bool,
    pub indexed: bool,
    pub roots: Vec<String>,
    pub scanned_at: Option<f64>,
    pub entries: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskProgress {
    pub files: f64,
    pub bytes: f64,
    pub current: String,
    pub elapsed_ms: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskDone {
    pub ok: bool,
    pub cancelled: bool,
    pub error: Option<String>,
    pub entries: Option<f64>,
    pub bytes: Option<f64>,
    pub roots: Vec<String>,
    pub mft: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DeletedItem {
    pub path: String,
    pub size: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FailedItem {
    pub path: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DiskDeleteResult {
    pub done: Vec<DeletedItem>,
    pub failed: Vec<FailedItem>,
    pub freed: f64,
    pub permanent: bool,
    pub cancelled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ScanStarted {
    pub started: bool,
    pub error: Option<String>,
}

fn parse<T: Default + for<'de> Deserialize<'de>>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap_or_default()
}

pub fn parse_volumes(v: &Value) -> Vec<DiskVolume> {
    v.as_array().map(|a| a.iter().filter(|x| x.get("mount").is_some_and(Value::is_string)).map(parse).collect()).unwrap_or_default()
}

pub fn parse_children(v: &Value) -> Option<DiskChildren> {
    v.is_object().then(|| parse(v))
}

pub fn parse_search(v: &Value) -> DiskSearchResult {
    parse(v)
}

pub fn parse_status(v: &Value) -> DiskStatus {
    parse(v)
}

pub fn parse_progress(v: &Value) -> DiskProgress {
    parse(v)
}

pub fn parse_done(v: &Value) -> DiskDone {
    parse(v)
}

pub fn parse_delete(v: &Value) -> DiskDeleteResult {
    parse(v)
}

pub fn parse_scan_started(v: &Value) -> ScanStarted {
    parse(v)
}

pub fn scan_args(roots: &[String], level: &str, excludes: &[String]) -> Value {
    json!([{ "roots": roots, "level": level, "excludes": excludes }])
}

pub fn fast_scan_args(drive: char) -> Value {
    json!([{ "drive": drive.to_string() }])
}

pub fn children_args(path: &str, sort: &str, limit: u32) -> Value {
    json!([{ "path": path, "sort": sort, "limit": limit }])
}

pub fn delete_args(paths: &[String], permanent: bool) -> Value {
    json!([{ "paths": paths, "permanent": permanent }])
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchQuery {
    pub query: Option<String>,
    pub kind: Option<String>,
    pub only: Option<String>,
    pub under: Option<String>,
    pub sort: Option<String>,
    pub min_size: Option<f64>,
    pub max_size: Option<f64>,
    pub after: Option<f64>,
    pub before: Option<f64>,
    pub limit: u32,
}

pub fn search_args(q: &SearchQuery) -> Value {
    let mut o = serde_json::Map::new();
    let strs = [("query", &q.query), ("kind", &q.kind), ("only", &q.only), ("under", &q.under), ("sort", &q.sort)];
    for (k, v) in strs {
        if let Some(s) = v {
            o.insert(k.into(), json!(s));
        }
    }
    for (k, v) in [("minSize", q.min_size), ("maxSize", q.max_size), ("after", q.after), ("before", q.before)] {
        if let Some(n) = v {
            o.insert(k.into(), json!(n));
        }
    }
    o.insert("limit".into(), json!(q.limit));
    json!([Value::Object(o)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_replies_tolerantly() {
        let vols = parse_volumes(&json!([{ "mount": "C:\\", "total": 10, "free": 4, "network": true }, { "label": "bad" }]));
        assert_eq!(vols.len(), 1);
        assert!(vols[0].network);
        let ch =
            parse_children(&json!({ "path": "/a", "size": 9, "total": 9, "items": [{ "path": "/a/b", "name": "b", "size": 3, "dir": true, "mtime": 5, "extra": 1 }] })).unwrap();
        assert_eq!(ch.items[0].size, 3.0);
        assert!(parse_children(&json!(null)).is_none());
        assert_eq!(parse_status(&json!({ "scanning": true, "roots": ["C:\\"], "scannedAt": 5 })).scanned_at, Some(5.0));
        assert_eq!(parse_status(&json!("junk")), DiskStatus::default());
        let d = parse_delete(&json!({ "done": [{ "path": "/a", "size": 4 }], "failed": [{ "path": "/b", "reason": "busy" }], "freed": 4, "permanent": false }));
        assert_eq!((d.done.len(), d.failed[0].reason.as_str(), d.freed), (1, "busy", 4.0));
        assert!(parse_done(&json!({ "ok": true, "mft": true })).mft);
        assert_eq!(parse_scan_started(&json!({ "started": false, "error": "busy" })).error.as_deref(), Some("busy"));
    }

    #[test]
    fn builds_args() {
        assert_eq!(scan_args(&["C:\\".into()], "balanced", &[]), json!([{ "roots": ["C:\\"], "level": "balanced", "excludes": [] }]));
        assert_eq!(fast_scan_args('C'), json!([{ "drive": "C" }]));
        assert_eq!(delete_args(&["/a".into()], true), json!([{ "paths": ["/a"], "permanent": true }]));
        assert_eq!(children_args("/a", "size", 500), json!([{ "path": "/a", "sort": "size", "limit": 500 }]));
        let q = SearchQuery { query: Some("x".into()), min_size: Some(5.0), limit: 100, ..Default::default() };
        assert_eq!(search_args(&q), json!([{ "query": "x", "minSize": 5.0, "limit": 100 }]));
    }

    #[test]
    fn checks_volumes() {
        let mut v = DiskVolume { mount: "c:\\".into(), fs: "NTFS".into(), kind: "fixed".into(), total: 100.0, free: 25.0, ..Default::default() };
        assert_eq!(v.fast_scan_drive(), Some('C'));
        assert_eq!(v.used_pct(), 75.0);
        v.network = true;
        assert_eq!(v.fast_scan_drive(), None);
    }
}
