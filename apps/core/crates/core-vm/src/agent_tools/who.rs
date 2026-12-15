use serde::{Deserialize, Serialize};

use super::overlap::{root_key, CheckoutChanges};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorPane {
    pub name: String,
    pub agent: String,
    #[serde(default)]
    pub status: Option<String>,
    pub dir: String,
    #[serde(default)]
    pub last_activity_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEditor {
    pub name: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    pub branch: Option<String>,
    pub root: String,
    pub same_checkout: bool,
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_activity_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhoIsEditing {
    pub repo: bool,
    pub editors: Vec<FileEditor>,
}

pub fn checkout_of<'a>(dir: &str, checkouts: &'a [CheckoutChanges]) -> Option<&'a CheckoutChanges> {
    let k = root_key(dir);
    let mut hits: Vec<&CheckoutChanges> = checkouts
        .iter()
        .filter(|c| {
            let r = root_key(&c.root);
            k == r || k.starts_with(&format!("{r}\\"))
        })
        .collect();
    hits.sort_by_key(|c| std::cmp::Reverse(c.root.encode_utf16().count()));
    hits.first().copied()
}

fn rel_of(file: &str, root: &str) -> Option<String> {
    let k = root_key(file);
    let r = root_key(root);
    if !k.starts_with(&format!("{r}\\")) {
        return None;
    }
    let base = root.trim_end_matches(['\\', '/']).encode_utf16().count() + 1;
    let units: Vec<u16> = file.replace('\\', "/").encode_utf16().collect();
    Some(String::from_utf16_lossy(units.get(base..).unwrap_or(&[])))
}

fn join_rel(root: &str, rel: &str) -> String {
    let sep = if root.contains('\\') { "\\" } else { "/" };
    format!("{}{sep}{}", root.trim_end_matches(['\\', '/']), rel.split('/').collect::<Vec<_>>().join(sep))
}

pub fn who_is_editing(file: &str, caller_dir: &str, others: &[EditorPane], checkouts: &[CheckoutChanges]) -> WhoIsEditing {
    let none = WhoIsEditing { repo: false, editors: Vec::new() };
    let Some(mine) = checkout_of(caller_dir, checkouts) else { return none };
    let Some(rel) = rel_of(file, &mine.root).filter(|r| !r.is_empty()) else { return none };
    let want = rel.to_lowercase();
    let mut editors = Vec::new();
    for p in others {
        let Some(co) = checkout_of(&p.dir, checkouts) else { continue };
        let same = root_key(&co.root) == root_key(&mine.root);
        let same_repo = match (co.common.as_deref().filter(|s| !s.is_empty()), mine.common.as_deref().filter(|s| !s.is_empty())) {
            (Some(a), Some(b)) => root_key(a) == root_key(b),
            _ => false,
        };
        if !same && !same_repo {
            continue;
        }
        if !co.files.iter().any(|f| f.to_lowercase() == want) {
            continue;
        }
        editors.push(FileEditor {
            name: p.name.clone(),
            agent: p.agent.clone(),
            status: p.status.clone().filter(|s| !s.is_empty()),
            branch: co.branch.clone(),
            root: co.root.clone(),
            same_checkout: same,
            file: if same { file.to_string() } else { join_rel(&co.root, &rel) },
            last_activity_at: p.last_activity_at.clone().filter(|s| !s.is_empty()),
        });
    }
    WhoIsEditing { repo: true, editors }
}
