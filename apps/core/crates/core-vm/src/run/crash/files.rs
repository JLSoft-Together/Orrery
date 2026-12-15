use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::CrashFrame;
use crate::js_re::Re;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileIndex {
    pub by_name: BTreeMap<String, Vec<String>>,
    pub all: Vec<String>,
}

pub fn file_index(files: &[String]) -> FileIndex {
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in files {
        let name = f.rsplit('/').next().unwrap_or(f);
        by_name.entry(name.to_string()).or_default().push(f.clone());
    }
    FileIndex { by_name, all: files.to_vec() }
}

fn re(cell: &'static OnceLock<Re>, src: &str) -> &'static Re {
    cell.get_or_init(|| Re::new(src, ""))
}

fn generated(f: &str) -> bool {
    static R: OnceLock<Re> = OnceLock::new();
    re(&R, r"(?:^|/)(?:build|\.dart_tool|generated|intermediates)/").is_match(f)
}

fn framework_pkg(pkg: &str) -> bool {
    static R: OnceLock<Re> = OnceLock::new();
    re(&R, r"^(?:android|androidx|java|javax|kotlin|kotlinx|dalvik|libcore|sun|com\.android|com\.google\.android|org\.jetbrains|okhttp3|okio|retrofit2|io\.reactivex)(?:\.|$)").is_match(pkg)
}

fn shortest(list: Vec<&String>) -> Option<String> {
    list.into_iter().min_by_key(|f| f.encode_utf16().count()).cloned()
}

fn jvm_file(frame: &CrashFrame, index: &FileIndex) -> Option<String> {
    static R: OnceLock<Re> = OnceLock::new();
    let pkg = frame.pkg_path.as_deref().unwrap_or("").replace('/', ".");
    if frame.file.is_empty() || !re(&R, r"\.(?:kt|java|kts)$").is_match(&frame.file) || framework_pkg(&pkg) {
        return None;
    }
    let list: Vec<&String> = index.by_name.get(&frame.file).map(|l| l.iter().filter(|f| !generated(f)).collect()).unwrap_or_default();
    let suffix = frame.pkg_path.as_deref().filter(|p| !p.is_empty()).map(|p| format!("{p}/{}", frame.file));
    let exact: Vec<&String> = suffix.as_ref().map_or_else(Vec::new, |s| list.iter().copied().filter(|f| *f == s || f.ends_with(&format!("/{s}"))).collect());
    if !exact.is_empty() {
        return shortest(exact);
    }
    (list.len() == 1).then(|| list[0].clone())
}

fn utf16_tail(s: &str, from: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    String::from_utf16_lossy(units.get(from..).unwrap_or(&[]))
}

fn dart_own(frame: &CrashFrame, index: &FileIndex, root: &str) -> Option<String> {
    let r = root.replace('\\', "/");
    let r = r.trim_end_matches('/');
    let abs = frame.file.replace('\\', "/");
    let b = r.as_bytes();
    let win = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    let same = if win { abs.to_lowercase().starts_with(&format!("{}/", r.to_lowercase())) } else { abs.starts_with(&format!("{r}/")) };
    let rel = if same { utf16_tail(&abs, r.encode_utf16().count() + 1) } else { String::new() };
    (!rel.is_empty() && index.all.contains(&rel)).then_some(rel)
}

pub fn frame_file(frame: &CrashFrame, index: &FileIndex, root: &str) -> Option<String> {
    if frame.lang == "jvm" {
        return jvm_file(frame, index);
    }
    match frame.dart_package.as_deref() {
        Some("dart" | "flutter" | "flutter_test" | "stack_trace" | "async") => None,
        None => dart_own(frame, index, root),
        Some(_) => {
            let name = frame.file.rsplit('/').next().unwrap_or(&frame.file);
            let want = format!("lib/{}", frame.file);
            let list: Vec<&String> = index.by_name.get(name).map(|l| l.iter().filter(|f| (**f == want || f.ends_with(&format!("/{want}"))) && !generated(f)).collect()).unwrap_or_default();
            shortest(list)
        }
    }
}
