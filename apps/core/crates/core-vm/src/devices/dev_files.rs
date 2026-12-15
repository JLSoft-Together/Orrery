use serde::{Deserialize, Serialize};

use crate::js::js_num;
use crate::update::state::to_fixed;

pub const SDCARD_ROOTS: [&str; 2] = ["/sdcard", "/data/local/tmp"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crumb {
    pub label: String,
    pub path: String,
}

pub fn join_path(dir: &str, name: &str) -> String {
    if dir == "/" {
        format!("/{name}")
    } else {
        format!("{dir}/{name}")
    }
}

pub fn crumbs(root: &str, dir: &str) -> Vec<Crumb> {
    let mut list = vec![Crumb { label: root.to_string(), path: root.to_string() }];
    let prefix = if root == "/" { "/".to_string() } else { format!("{root}/") };
    if dir == root || !dir.starts_with(&prefix) {
        return list;
    }
    let mut at = root.to_string();
    for seg in dir[prefix.len()..].split('/') {
        at = join_path(&at, seg);
        list.push(Crumb { label: seg.to_string(), path: at.clone() });
    }
    list
}

pub fn parent_of(root: &str, dir: &str) -> Option<String> {
    if dir == root {
        return None;
    }
    let cut = match dir.rfind('/') {
        Some(i) => &dir[..i],
        None => {
            let mut it = dir.chars();
            it.next_back();
            it.as_str()
        }
    };
    Some(if cut.is_empty() { "/".to_string() } else { cut.to_string() })
}

pub fn valid_name(n: &str) -> bool {
    let len = n.encode_utf16().count();
    (1..=255).contains(&len) && n != "." && n != ".." && !n.contains(['/', '\u{0}', '\n', '\r'])
}

pub fn fmt_bytes(n: f64) -> String {
    if n < 1024.0 {
        format!("{} B", js_num(n))
    } else if n < 1024.0 * 1024.0 {
        format!("{} KB", to_fixed(n / 1024.0, 1))
    } else if n < 1024f64.powi(3) {
        format!("{} MB", to_fixed(n / 1024.0 / 1024.0, 1))
    } else {
        format!("{} GB", to_fixed(n / 1024f64.powi(3), 2))
    }
}

pub fn progress_pct(done: f64, total: Option<f64>) -> Option<i64> {
    let total = total.filter(|t| *t != 0.0)?;
    Some(((done / total) * 100.0 + 0.5).floor().min(100.0) as i64)
}

pub fn opens_as_dir(kind: &str) -> bool {
    kind == "dir" || kind == "link"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breadcrumbs_and_sizes() {
        assert_eq!(crumbs("/", "/files/x").iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["/", "/files", "/files/x"]);
        assert_eq!(crumbs("/sdcard", "/data/local/tmp").len(), 1);
        assert_eq!(parent_of("/", "/files").as_deref(), Some("/"));
        assert_eq!(parent_of("/sdcard", "/sdcard"), None);
        assert_eq!(fmt_bytes(1536.0), "1.5 KB");
        assert_eq!(fmt_bytes(1280.0), "1.3 KB");
        assert_eq!(fmt_bytes(3.0 * 1024f64.powi(3)), "3.00 GB");
        assert_eq!(progress_pct(50.0, Some(0.0)), None);
        assert_eq!(progress_pct(300.0, Some(200.0)), Some(100));
        assert!(!valid_name("a\nb"));
        assert!(opens_as_dir("link") && !opens_as_dir("file"));
    }
}
