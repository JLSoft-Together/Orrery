use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_path: Option<String>,
    #[serde(default)]
    pub x: String,
    #[serde(default)]
    pub y: String,
    pub kind: ChangeKind,
    #[serde(default)]
    pub staged: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binary: Option<bool>,
}

impl ChangeEntry {
    pub fn new(path: &str, x: &str, y: &str, kind: ChangeKind) -> ChangeEntry {
        ChangeEntry { path: path.into(), orig_path: None, x: x.into(), y: y.into(), kind, staged: x != ".", added: None, removed: None, binary: None }
    }
}

pub fn kind_letter(kind: ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Modified => "M",
        ChangeKind::Added => "A",
        ChangeKind::Deleted => "D",
        ChangeKind::Renamed => "R",
        ChangeKind::Untracked => "U",
        ChangeKind::Conflict => "!",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KindTone {
    Mod,
    Add,
    Del,
    Warning,
}

pub fn kind_tone(kind: ChangeKind) -> KindTone {
    match kind {
        ChangeKind::Modified | ChangeKind::Renamed => KindTone::Mod,
        ChangeKind::Added | ChangeKind::Untracked => KindTone::Add,
        ChangeKind::Deleted => KindTone::Del,
        ChangeKind::Conflict => KindTone::Warning,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StageState {
    Staged,
    Partial,
    None,
}

pub fn stage_state(kind: ChangeKind, x: &str, y: &str) -> StageState {
    if kind == ChangeKind::Untracked || kind == ChangeKind::Conflict || x == "." || x == "?" {
        return StageState::None;
    }
    if y == "." {
        StageState::Staged
    } else {
        StageState::Partial
    }
}

pub fn entry_stage(e: &ChangeEntry) -> StageState {
    stage_state(e.kind, &e.x, &e.y)
}

pub fn staged_count(entries: &[ChangeEntry]) -> usize {
    entries.iter().filter(|e| entry_stage(e) != StageState::None).count()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeGroupKey {
    Conflicts,
    Changed,
    Untracked,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChangeGroup {
    pub key: ChangeGroupKey,
    pub items: Vec<ChangeEntry>,
}

pub fn group_changes(entries: &[ChangeEntry]) -> Vec<ChangeGroup> {
    let pick = |f: &dyn Fn(ChangeKind) -> bool| entries.iter().filter(|e| f(e.kind)).cloned().collect::<Vec<_>>();
    [
        (ChangeGroupKey::Conflicts, pick(&|k| k == ChangeKind::Conflict)),
        (ChangeGroupKey::Changed, pick(&|k| k != ChangeKind::Conflict && k != ChangeKind::Untracked)),
        (ChangeGroupKey::Untracked, pick(&|k| k == ChangeKind::Untracked)),
    ]
    .into_iter()
    .filter(|(_, items)| !items.is_empty())
    .map(|(key, items)| ChangeGroup { key, items })
    .collect()
}

fn sep(root: &str) -> &'static str {
    if root.contains('\\') {
        "\\"
    } else {
        "/"
    }
}

pub fn absolute_in(root: &str, rel: &str) -> String {
    let base = root.strip_suffix(['\\', '/']).unwrap_or(root);
    let s = sep(root);
    format!("{base}{s}{}", rel.split('/').collect::<Vec<_>>().join(s))
}

pub fn dir_of_rel(rel: &str) -> &str {
    rel.rfind('/').map_or("", |i| &rel[..i])
}

fn norm(p: &str) -> String {
    p.replace('\\', "/").trim_end_matches('/').to_string()
}

fn drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

pub fn same_path(a: &str, b: &str, is_mac: bool) -> bool {
    if is_mac || drive(a) {
        norm(a).to_lowercase() == norm(b).to_lowercase()
    } else {
        norm(a) == norm(b)
    }
}

pub fn path_key(p: &str, is_mac: bool) -> String {
    if is_mac || drive(p) {
        norm(p).to_lowercase()
    } else {
        norm(p)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GitMarks {
    pub files: BTreeMap<String, ChangeKind>,
    pub dirs: BTreeSet<String>,
}

pub fn git_marks(root: &str, entries: &[ChangeEntry], is_mac: bool) -> GitMarks {
    let mut out = GitMarks::default();
    for e in entries {
        out.files.insert(path_key(&absolute_in(root, &e.path), is_mac), e.kind);
        let mut d = dir_of_rel(&e.path);
        while !d.is_empty() {
            if !out.dirs.insert(path_key(&absolute_in(root, d), is_mac)) {
                break;
            }
            d = dir_of_rel(d);
        }
    }
    out
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    pub shift: bool,
}

pub fn file_step_key(key: &str, m: Mods) -> i8 {
    if m.ctrl || m.meta || m.alt || m.shift {
        return 0;
    }
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

pub fn is_show_diff_key(code: &str, m: Mods, is_mac: bool) -> bool {
    code == "KeyD" && !m.shift && if is_mac { m.meta && m.alt && !m.ctrl } else { m.ctrl && !m.alt && !m.meta }
}

pub const SIDEWAYS_STEP: f64 = 40.0;
