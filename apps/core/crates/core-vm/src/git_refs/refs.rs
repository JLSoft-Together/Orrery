use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RefKind {
    Head,
    Local,
    Remote,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefLabel {
    pub kind: RefKind,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LogRef {
    #[serde(rename = "ref")]
    pub reference: String,
    pub name: String,
    #[serde(default)]
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LocalRef {
    #[serde(rename = "ref")]
    pub reference: String,
    pub name: String,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub upstream: Option<String>,
    #[serde(default)]
    pub ahead: i64,
    #[serde(default)]
    pub behind: i64,
    #[serde(default)]
    pub gone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RemoteGroup {
    pub name: String,
    pub refs: Vec<LogRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RefsHead {
    pub branch: Option<String>,
    pub hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RefsOk {
    #[serde(default)]
    pub root: String,
    pub head: RefsHead,
    pub local: Vec<LocalRef>,
    pub remotes: Vec<RemoteGroup>,
    pub tags: Vec<LogRef>,
    #[serde(default)]
    pub me: Option<String>,
}

pub fn parse_decorations(d: &str, remotes: &[String]) -> Vec<RefLabel> {
    let parts: Vec<&str> = d.split(", ").map(crate::js::js_trim).filter(|s| !s.is_empty()).collect();
    let mut labels: Vec<RefLabel> = Vec::new();
    let mut remote_names: Vec<String> = Vec::new();
    let label = |kind, name: &str, current| RefLabel { kind, name: name.to_string(), current, remote: None };
    for p in parts {
        if p == "HEAD" {
            labels.push(label(RefKind::Head, "HEAD", Some(true)));
        } else if let Some(n) = p.strip_prefix("HEAD -> ") {
            labels.push(label(RefKind::Local, n, Some(true)));
        } else if let Some(n) = p.strip_prefix("tag: ") {
            labels.push(label(RefKind::Tag, n, None));
        } else if remotes.iter().any(|r| p.starts_with(&format!("{r}/"))) {
            if !p.ends_with("/HEAD") && !remote_names.iter().any(|x| x == p) {
                remote_names.push(p.to_string());
            }
        } else {
            labels.push(label(RefKind::Local, p, None));
        }
    }
    for l in labels.iter_mut() {
        if l.kind != RefKind::Local {
            continue;
        }
        if let Some(r) = remotes.iter().find(|rem| remote_names.iter().any(|x| *x == format!("{rem}/{}", l.name))) {
            let full = format!("{r}/{}", l.name);
            l.remote = Some(r.clone());
            remote_names.retain(|x| *x != full);
        }
    }
    let remote_labels: Vec<RefLabel> = remote_names.into_iter().map(|name| RefLabel { kind: RefKind::Remote, name, current: None, remote: None }).collect();
    match labels.iter().position(|l| l.kind == RefKind::Tag) {
        None => labels.into_iter().chain(remote_labels).collect(),
        Some(at) => {
            let tail = labels.split_off(at);
            labels.into_iter().chain(remote_labels).chain(tail).collect()
        }
    }
}

pub fn label_text(l: &RefLabel) -> String {
    match &l.remote {
        Some(r) if !r.is_empty() => format!("{r} & {}", l.name),
        _ => l.name.clone(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    Head,
    Local,
    Remote,
    Tags,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RefRow {
    Section {
        id: String,
        section: Section,
        depth: usize,
        expanded: bool,
    },
    Folder {
        id: String,
        name: String,
        depth: usize,
        expanded: bool,
    },
    #[serde(rename_all = "camelCase")]
    Ref {
        id: String,
        #[serde(rename = "ref")]
        reference: String,
        name: String,
        leaf: String,
        depth: usize,
        ref_kind: RefKind,
        current: bool,
        tracked: bool,
        ahead: i64,
        behind: i64,
        gone: bool,
        favorite: bool,
    },
}

impl RefRow {
    pub fn id(&self) -> &str {
        match self {
            RefRow::Section { id, .. } | RefRow::Folder { id, .. } | RefRow::Ref { id, .. } => id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefTreeOpts {
    #[serde(default)]
    pub favorites: BTreeSet<String>,
    #[serde(default = "yes")]
    pub group: bool,
    #[serde(default = "yes")]
    pub tags: bool,
}

fn yes() -> bool {
    true
}

impl Default for RefTreeOpts {
    fn default() -> Self {
        RefTreeOpts { favorites: BTreeSet::new(), group: true, tags: true }
    }
}

#[derive(Clone)]
struct Leaf {
    reference: String,
    name: String,
    kind: RefKind,
    current: bool,
    tracked: bool,
    ahead: i64,
    behind: i64,
    gone: bool,
    favorite: bool,
}

fn slice_utf16(s: &str, from: usize) -> &str {
    let mut units = 0;
    for (i, c) in s.char_indices() {
        if units >= from {
            return &s[i..];
        }
        units += c.len_utf16();
    }
    ""
}

struct Nest<'a> {
    collapsed: &'a BTreeSet<String>,
    open: bool,
    group: bool,
}

fn nest(rows: &mut Vec<RefRow>, leaves: Vec<Leaf>, id_base: &str, depth: usize, strip: &str, ctx: &Nest<'_>) {
    let strip_len = strip.encode_utf16().count();
    let mut folders: Vec<(String, Vec<Leaf>)> = Vec::new();
    let mut direct: Vec<Leaf> = Vec::new();
    for l in leaves {
        let rest = slice_utf16(&l.name, strip_len).to_string();
        let slash = if ctx.group { rest.find('/') } else { None };
        match slash {
            None => direct.push(l),
            Some(i) => {
                let f = rest[..i].to_string();
                match folders.iter_mut().find(|(k, _)| *k == f) {
                    Some((_, list)) => list.push(l),
                    None => folders.push((f, vec![l])),
                }
            }
        }
    }
    direct.sort_by_key(|l| !l.favorite);
    for l in direct {
        let leaf = slice_utf16(&l.name, strip_len).to_string();
        rows.push(RefRow::Ref {
            id: format!("r:{}", l.reference),
            reference: l.reference,
            name: l.name,
            leaf,
            depth,
            ref_kind: l.kind,
            current: l.current,
            tracked: l.tracked,
            ahead: l.ahead,
            behind: l.behind,
            gone: l.gone,
            favorite: l.favorite,
        });
    }
    for (f, list) in folders {
        let id = format!("{id_base}/{f}");
        let expanded = ctx.open || !ctx.collapsed.contains(&id);
        rows.push(RefRow::Folder { id: id.clone(), name: f.clone(), depth, expanded });
        if expanded {
            nest(rows, list, &id, depth + 1, &format!("{strip}{f}/"), ctx);
        }
    }
}

fn plain(reference: &str, name: &str, kind: RefKind, favorite: bool) -> Leaf {
    Leaf { reference: reference.into(), name: name.into(), kind, current: false, tracked: false, ahead: 0, behind: 0, gone: false, favorite }
}

pub fn ref_tree(refs: &RefsOk, filter: &str, collapsed: &BTreeSet<String>, opts: &RefTreeOpts) -> Vec<RefRow> {
    let q = crate::js::js_trim(filter).to_lowercase();
    let matches = |name: &str| q.is_empty() || name.to_lowercase().contains(&q);
    let filtering = !q.is_empty();
    let fav = |r: &str| opts.favorites.contains(r);
    let ctx = Nest { collapsed, open: filtering, group: opts.group };
    let mut rows = vec![RefRow::Section { id: "head".into(), section: Section::Head, depth: 0, expanded: true }];
    let local: Vec<Leaf> = refs
        .local
        .iter()
        .filter(|l| matches(&l.name))
        .map(|l| Leaf {
            reference: l.reference.clone(),
            name: l.name.clone(),
            kind: RefKind::Local,
            current: refs.head.branch.as_deref() == Some(l.name.as_str()),
            tracked: l.upstream.as_deref().is_some_and(|u| !u.is_empty()),
            ahead: l.ahead,
            behind: l.behind,
            gone: l.gone,
            favorite: fav(&l.reference),
        })
        .collect();
    let section_open = |id: &str, empty: bool, rows: &mut Vec<RefRow>, sec: Section| -> Option<bool> {
        if filtering && empty {
            return None;
        }
        let expanded = filtering || !collapsed.contains(id);
        rows.push(RefRow::Section { id: id.into(), section: sec, depth: 0, expanded });
        Some(expanded)
    };
    let local_empty = local.is_empty();
    if section_open("local", local_empty, &mut rows, Section::Local) == Some(true) {
        nest(&mut rows, local, "local", 1, "", &ctx);
    }
    let remote_leaves: Vec<(String, Vec<Leaf>)> = refs
        .remotes
        .iter()
        .map(|g| (g.name.clone(), g.refs.iter().filter(|r| matches(&r.name)).map(|r| plain(&r.reference, &r.name, RefKind::Remote, fav(&r.reference))).collect()))
        .collect();
    let remote_empty = remote_leaves.iter().all(|(_, l)| l.is_empty());
    if section_open("remote", remote_empty, &mut rows, Section::Remote) == Some(true) {
        for (name, leaves) in remote_leaves {
            if filtering && leaves.is_empty() {
                continue;
            }
            let id = format!("remote/{name}");
            let expanded = filtering || !collapsed.contains(&id);
            rows.push(RefRow::Folder { id: id.clone(), name: name.clone(), depth: 1, expanded });
            if expanded {
                nest(&mut rows, leaves, &id, 2, &format!("{name}/"), &ctx);
            }
        }
    }
    if opts.tags {
        let tags: Vec<Leaf> = refs.tags.iter().filter(|t| matches(&t.name)).map(|t| plain(&t.reference, &t.name, RefKind::Tag, fav(&t.reference))).collect();
        if section_open("tags", tags.is_empty(), &mut rows, Section::Tags) == Some(true) {
            nest(&mut rows, tags, "tags", 1, "", &ctx);
        }
    }
    rows
}

pub fn expandable_ids(refs: &RefsOk, opts: &RefTreeOpts) -> Vec<String> {
    ref_tree(refs, "", &BTreeSet::new(), opts)
        .into_iter()
        .filter(|r| matches!(r, RefRow::Folder { .. }) || matches!(r, RefRow::Section { section, .. } if *section != Section::Head))
        .map(|r| r.id().to_string())
        .collect()
}
