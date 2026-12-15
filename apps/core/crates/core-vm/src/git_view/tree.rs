use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::changes::ChangeEntry;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ChangesTreeRow {
    Dir { path: String, name: String, depth: usize, count: usize, expanded: bool },
    File { entry: ChangeEntry, depth: usize },
}

#[derive(Default)]
struct Dir<'a> {
    dirs: BTreeMap<&'a str, Dir<'a>>,
    files: Vec<&'a ChangeEntry>,
    count: usize,
}

pub(crate) fn by_name(a: &str, b: &str) -> Ordering {
    let (la, lb) = (a.to_lowercase(), b.to_lowercase());
    la.encode_utf16().cmp(lb.encode_utf16()).then_with(|| a.encode_utf16().cmp(b.encode_utf16()))
}

fn file_name(rel: &str) -> &str {
    rel.rfind('/').map_or(rel, |i| &rel[i + 1..])
}

fn walk(dir: &Dir<'_>, prefix: &str, depth: usize, collapsed: &BTreeSet<String>, rows: &mut Vec<ChangesTreeRow>) {
    let mut names: Vec<&&str> = dir.dirs.keys().collect();
    names.sort_by(|a, b| by_name(a, b));
    for name in names {
        let mut node = &dir.dirs[*name];
        let mut label = name.to_string();
        let mut path = if prefix.is_empty() { name.to_string() } else { format!("{prefix}/{name}") };
        while node.files.is_empty() && node.dirs.len() == 1 {
            let (child, sub) = node.dirs.iter().next().map(|(k, v)| (*k, v)).unwrap_or(("", node));
            label.push('/');
            label.push_str(child);
            path.push('/');
            path.push_str(child);
            node = sub;
        }
        let expanded = !collapsed.contains(&path);
        rows.push(ChangesTreeRow::Dir { path: path.clone(), name: label, depth, count: node.count, expanded });
        if expanded {
            walk(node, &path, depth + 1, collapsed, rows);
        }
    }
    let mut files = dir.files.clone();
    files.sort_by(|a, b| by_name(file_name(&a.path), file_name(&b.path)));
    for e in files {
        rows.push(ChangesTreeRow::File { entry: e.clone(), depth });
    }
}

pub fn changes_tree(entries: &[ChangeEntry], collapsed: &BTreeSet<String>) -> Vec<ChangesTreeRow> {
    let mut root = Dir::default();
    for e in entries {
        let mut parts: Vec<&str> = e.path.split('/').collect();
        parts.pop();
        let mut at = &mut root;
        at.count += 1;
        for p in parts {
            at = at.dirs.entry(p).or_default();
            at.count += 1;
        }
        at.files.push(e);
    }
    let mut rows = Vec::new();
    walk(&root, "", 0, collapsed, &mut rows);
    rows
}
