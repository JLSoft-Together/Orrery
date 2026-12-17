use core_vm::git_refs::{RefKind, RefRow, RefsOk, Section};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeAct {
    None,
    Focus(usize),
    Toggle(String),
    Pick(Option<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefPick {
    pub reference: String,
    pub name: String,
    pub kind: RefKind,
    pub current: bool,
    pub favorite: bool,
}

impl RefPick {
    pub fn of(row: &RefRow) -> Option<RefPick> {
        match row {
            RefRow::Ref { reference, name, ref_kind, current, favorite, .. } => {
                Some(RefPick { reference: reference.clone(), name: name.clone(), kind: *ref_kind, current: *current, favorite: *favorite })
            }
            _ => None,
        }
    }

    pub fn is_branch(&self) -> bool {
        self.kind == RefKind::Local || (self.kind == RefKind::Remote && !self.reference.ends_with("/HEAD"))
    }
}

pub fn depth_of(row: &RefRow) -> usize {
    match row {
        RefRow::Section { depth, .. } | RefRow::Folder { depth, .. } | RefRow::Ref { depth, .. } => *depth,
    }
}

pub fn is_head(row: &RefRow) -> bool {
    matches!(row, RefRow::Section { section: Section::Head, .. })
}

pub fn expanded_of(row: &RefRow) -> Option<bool> {
    match row {
        RefRow::Folder { expanded, .. } => Some(*expanded),
        RefRow::Section { expanded, .. } if !is_head(row) => Some(*expanded),
        _ => None,
    }
}

pub fn activate(row: &RefRow, branch: Option<&str>) -> TreeAct {
    let flip = |r: &str| TreeAct::Pick((branch != Some(r)).then(|| r.to_owned()));
    match row {
        RefRow::Ref { reference, .. } => flip(reference),
        _ if is_head(row) => flip("HEAD"),
        _ => TreeAct::Toggle(row.id().to_owned()),
    }
}

pub fn shown_as_filter(row: &RefRow, branch: Option<&str>) -> bool {
    match row {
        RefRow::Ref { reference, .. } => branch == Some(reference.as_str()),
        _ => is_head(row) && branch == Some("HEAD"),
    }
}

fn parent_of(rows: &[RefRow], at: usize) -> Option<usize> {
    let depth = depth_of(rows.get(at)?);
    (0..at).rev().find(|i| depth_of(&rows[*i]) < depth)
}

pub fn tree_key(rows: &[RefRow], focused: Option<&str>, key: &str, page: usize, branch: Option<&str>) -> TreeAct {
    let Some(last) = rows.len().checked_sub(1) else { return TreeAct::None };
    let at = focused.and_then(|id| rows.iter().position(|r| r.id() == id));
    let cur = at.unwrap_or(0);
    let row = &rows[cur];
    match key {
        "down" => TreeAct::Focus(at.map_or(0, |i| (i + 1).min(last))),
        "up" => TreeAct::Focus(cur.saturating_sub(1)),
        "home" => TreeAct::Focus(0),
        "end" => TreeAct::Focus(last),
        "pagedown" => TreeAct::Focus((cur + page.max(1)).min(last)),
        "pageup" => TreeAct::Focus(cur.saturating_sub(page.max(1))),
        "right" => match expanded_of(row) {
            Some(false) => TreeAct::Toggle(row.id().to_owned()),
            Some(true) if rows.get(cur + 1).is_some_and(|n| depth_of(n) > depth_of(row)) => TreeAct::Focus(cur + 1),
            _ => TreeAct::None,
        },
        "left" => match (expanded_of(row), parent_of(rows, cur)) {
            (Some(true), _) => TreeAct::Toggle(row.id().to_owned()),
            (_, Some(p)) => TreeAct::Focus(p),
            _ => TreeAct::None,
        },
        "enter" | "space" => activate(row, branch),
        _ => TreeAct::None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allowed {
    pub fetch: bool,
    pub update: bool,
    pub push: bool,
    pub create: bool,
    pub delete: bool,
    pub compare: bool,
    pub favorite: bool,
    pub navigate: bool,
}

pub fn allowed(pick: Option<&RefPick>, has_root: bool, head_branch: bool, busy: bool) -> Allowed {
    let write = has_root && !busy;
    let branch = pick.is_some_and(RefPick::is_branch);
    let other = branch && pick.is_some_and(|p| !p.current);
    let local = pick.is_some_and(|p| p.kind == RefKind::Local);
    Allowed {
        fetch: write,
        update: write && local,
        push: write && if pick.is_some() { local } else { head_branch },
        create: write,
        delete: write && other,
        compare: has_root && other,
        favorite: has_root && branch,
        navigate: has_root && pick.is_some(),
    }
}

pub fn push_ref(pick: Option<&RefPick>, refs: &RefsOk) -> Option<String> {
    match pick {
        Some(p) => (p.kind == RefKind::Local).then(|| p.reference.clone()),
        None => refs.head.branch.as_deref().filter(|b| !b.is_empty()).map(|b| format!("refs/heads/{b}")),
    }
}

pub fn hash_of(refs: &RefsOk, reference: &str) -> Option<String> {
    let local = refs.local.iter().map(|l| (&l.reference, &l.hash));
    let remote = refs.remotes.iter().flat_map(|g| g.refs.iter()).map(|r| (&r.reference, &r.hash));
    let tags = refs.tags.iter().map(|r| (&r.reference, &r.hash));
    local.chain(remote).chain(tags).find(|(r, _)| r.as_str() == reference).map(|(_, h)| h.clone())
}

pub fn short_ref(reference: &str) -> &str {
    ["refs/heads/", "refs/remotes/", "refs/tags/"].iter().find_map(|p| reference.strip_prefix(p)).unwrap_or(reference)
}

#[cfg(test)]
#[path = "refs_model_tests.rs"]
mod tests;
