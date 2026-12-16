use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::collate::{Collator, Strength};
use crate::git_view::changes::same_path;

const BASE_NAME: Collator = Collator { strength: Strength::Base, numeric: false };

pub const EXCLUDED_NAMES: [&str; 4] = [".git", "node_modules", "dist", "target"];

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub directory: bool,
    pub out_of_root: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TreeRow {
    pub path: String,
    pub name: String,
    pub directory: bool,
    pub depth: usize,
    pub expanded: bool,
    pub out_of_root: bool,
}

pub type Listings = BTreeMap<String, Vec<DirEntry>>;

pub fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

pub fn is_visible(entry: &DirEntry, show_hidden: bool) -> bool {
    !EXCLUDED_NAMES.contains(&entry.name.as_str()) && (show_hidden || !is_hidden(&entry.name))
}

fn units_cmp(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

pub fn sort_entries(entries: &[DirEntry]) -> Vec<DirEntry> {
    let mut out = entries.to_vec();
    out.sort_by(|a, b| {
        if a.directory != b.directory {
            return if a.directory { Ordering::Less } else { Ordering::Greater };
        }
        BASE_NAME.compare(&a.name, &b.name).then_with(|| units_cmp(&a.name, &b.name))
    });
    out
}

pub fn visible_entries(entries: &[DirEntry], show_hidden: bool) -> Vec<DirEntry> {
    let kept: Vec<DirEntry> = entries.iter().filter(|e| is_visible(e, show_hidden)).cloned().collect();
    sort_entries(&kept)
}

pub fn can_expand(entry: &DirEntry) -> bool {
    entry.directory && !entry.out_of_root
}

pub fn root_name(root: &str) -> String {
    let cut = root.rfind(['/', '\\']);
    match cut {
        Some(i) if i + 1 != root.len() => root[i + 1..].to_string(),
        _ => root.to_string(),
    }
}

pub fn flatten_tree(root: &str, listings: &Listings, expanded: &BTreeSet<String>, show_hidden: bool, root_expanded: bool) -> Vec<TreeRow> {
    let mut rows = vec![TreeRow { path: root.to_string(), name: root_name(root), directory: true, depth: 0, expanded: root_expanded, out_of_root: false }];
    let mut walked = BTreeSet::new();
    if root_expanded {
        walk(root, 1, listings, expanded, show_hidden, &mut walked, &mut rows);
    }
    rows
}

fn walk(dir: &str, depth: usize, listings: &Listings, expanded: &BTreeSet<String>, show_hidden: bool, walked: &mut BTreeSet<String>, rows: &mut Vec<TreeRow>) {
    if !walked.insert(dir.to_string()) {
        return;
    }
    let empty = Vec::new();
    for entry in visible_entries(listings.get(dir).unwrap_or(&empty), show_hidden) {
        let open = can_expand(&entry) && expanded.contains(&entry.path);
        rows.push(TreeRow { path: entry.path.clone(), name: entry.name.clone(), directory: entry.directory, depth, expanded: open, out_of_root: entry.out_of_root });
        if open {
            walk(&entry.path, depth + 1, listings, expanded, show_hidden, walked, rows);
        }
    }
}

pub fn toggle_expanded(expanded: &BTreeSet<String>, path: &str) -> BTreeSet<String> {
    let mut next = expanded.clone();
    if !next.remove(path) {
        next.insert(path.to_string());
    }
    next
}

pub fn open_directories(rows: &[TreeRow], root: &str) -> Vec<String> {
    let mut out = vec![root.to_string()];
    for r in rows.iter().filter(|r| r.expanded) {
        if !out.contains(&r.path) {
            out.push(r.path.clone());
        }
    }
    out
}

pub fn resolve_focus_index(rows: &[TreeRow], focused: Option<&str>, fallback: f64) -> usize {
    let Some(f) = focused else { return 0 };
    if rows.is_empty() {
        return 0;
    }
    match rows.iter().position(|r| r.path == f) {
        Some(i) => i,
        None => fallback.max(0.0).min((rows.len() - 1) as f64) as usize,
    }
}

fn drive_only(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

pub fn parent_directory(p: &str) -> String {
    match p.rfind(['/', '\\']) {
        None => p.to_string(),
        Some(0) => {
            let head = &p[..1];
            head.to_string()
        }
        Some(cut) => {
            if drive_only(&p[..cut]) {
                p[..=cut].to_string()
            } else {
                p[..cut].to_string()
            }
        }
    }
}

pub fn create_target_directory(rows: &[TreeRow], focused: Option<&str>, root: &str) -> String {
    let row = focused.and_then(|f| rows.iter().find(|r| r.path == f));
    match row {
        Some(r) if r.depth != 0 => {
            if r.directory && !r.out_of_root {
                r.path.clone()
            } else {
                parent_directory(&r.path)
            }
        }
        _ => root.to_string(),
    }
}

pub fn relative_to(root: &str, p: &str) -> String {
    let r = root.trim_end_matches(['/', '\\']);
    let (rl, pl) = (r.chars().count(), p.chars().count());
    if pl <= rl {
        return String::new();
    }
    p.chars().skip(rl + 1).collect::<String>().replace('\\', "/")
}

pub fn file_glyph(name: &str) -> &'static str {
    let Some(dot) = name.rfind('.') else { return "file" };
    if dot == 0 {
        return "file";
    }
    let ext = name[dot + 1..].to_lowercase();
    const CODE: [&str; 28] = [
        "ts", "tsx", "js", "jsx", "mjs", "cjs", "vue", "rs", "py", "go", "java", "kt", "swift", "c", "h", "cpp", "cs", "rb", "php", "sh", "ps1", "css", "scss", "html", "toml", "yaml", "yml", "xml",
    ];
    const IMAGE: [&str; 9] = ["png", "jpg", "jpeg", "gif", "svg", "webp", "ico", "bmp", "avif"];
    const TEXT: [&str; 5] = ["md", "mdx", "txt", "log", "csv"];
    let e = ext.as_str();
    if CODE.contains(&e) || e == "sql" {
        "code"
    } else if e == "json" {
        "json"
    } else if IMAGE.contains(&e) {
        "image"
    } else if TEXT.contains(&e) {
        "text"
    } else {
        "file"
    }
}

fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

pub fn moved_path(p: &str, from: &str, to: &str, is_mac: bool) -> Option<String> {
    if same_path(p, from, is_mac) {
        return Some(to.to_string());
    }
    let base = from.trim_end_matches(is_sep);
    let pc: Vec<char> = p.chars().collect();
    let bl = base.chars().count();
    if pc.len() <= bl + 1 || !is_sep(pc[bl]) {
        return None;
    }
    let head: String = pc[..bl].iter().collect();
    if !same_path(&head, base, is_mac) {
        return None;
    }
    let sep = if to.contains('\\') { '\\' } else { '/' };
    let tail: String = pc[bl + 1..].iter().collect();
    Some(format!("{}{}{}", to.trim_end_matches(is_sep), sep, tail))
}

pub fn is_within_entry(p: &str, entry: &str, is_mac: bool) -> bool {
    moved_path(p, entry, entry, is_mac).is_some()
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct RenamablePane {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PanePatch {
    pub key: String,
    pub patch: PathPatch,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PathPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
}

pub fn renamed_pane_patches(panes: &[RenamablePane], from: &str, to: &str, is_mac: bool) -> Vec<PanePatch> {
    let mut out = Vec::new();
    for p in panes {
        if !p.kind.as_deref().is_some_and(|k| matches!(k, "file" | "run" | "changes" | "log")) {
            continue;
        }
        let mv = |v: &Option<String>| v.as_deref().filter(|s| !s.is_empty()).and_then(|s| moved_path(s, from, to, is_mac));
        let patch = PathPatch { path: mv(&p.path), cwd: mv(&p.cwd), root: mv(&p.root) };
        if patch.path.is_some() || patch.cwd.is_some() || patch.root.is_some() {
            out.push(PanePatch { key: p.key.clone(), patch });
        }
    }
    out
}

pub fn trashed_pane_keys(panes: &[RenamablePane], trashed: &str, is_mac: bool) -> Vec<String> {
    panes
        .iter()
        .filter(|p| p.kind.as_deref() == Some("file") && p.path.as_deref().is_some_and(|x| !x.is_empty() && is_within_entry(x, trashed, is_mac)))
        .map(|p| p.key.clone())
        .collect()
}
