#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuickKind {
    DevUrl,
    Browser,
    OpenFile,
    Changes,
    Log,
    Browse,
    Home,
}

impl QuickKind {
    pub fn key(self) -> &'static str {
        match self {
            QuickKind::DevUrl => "launch.q.devUrl",
            QuickKind::Browser => "launch.q.browser",
            QuickKind::OpenFile => "launch.q.file",
            QuickKind::Changes => "launch.q.changes",
            QuickKind::Log => "launch.q.log",
            QuickKind::Browse => "launch.q.browse",
            QuickKind::Home => "launch.q.home",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            QuickKind::DevUrl => "devurl",
            QuickKind::Browser => "browser",
            QuickKind::OpenFile => "file",
            QuickKind::Changes => "changes",
            QuickKind::Log => "log",
            QuickKind::Browse => "browse",
            QuickKind::Home => "home",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuickAction {
    Files { root: Option<String> },
    Changes { repo: String },
    Log { repo: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickRow {
    pub kind: QuickKind,
    pub reason: Option<&'static str>,
}

impl QuickRow {
    pub fn enabled(&self) -> bool {
        self.reason.is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickCtx {
    pub local: bool,
    pub has_project: bool,
    pub repo: bool,
    pub browsing: bool,
}

pub fn rows(ctx: QuickCtx) -> Vec<QuickRow> {
    let row = |kind, reason| QuickRow { kind, reason };
    let mut out = vec![row(QuickKind::DevUrl, Some("launch.q.devUrlLocked")), row(QuickKind::Browser, Some("launch.q.browserLocked")), row(QuickKind::OpenFile, (!ctx.local).then_some("launch.q.remote"))];
    if ctx.local && ctx.repo && ctx.has_project {
        out.push(row(QuickKind::Changes, None));
        out.push(row(QuickKind::Log, None));
    }
    out.push(row(QuickKind::Browse, (!ctx.local).then_some("launch.q.remote").or(ctx.browsing.then_some("launch.q.busy"))));
    out.push(row(QuickKind::Home, (!ctx.local).then_some("launch.q.remote")));
    out
}

pub fn action_for(kind: QuickKind, project: Option<&str>) -> Option<QuickAction> {
    match kind {
        QuickKind::OpenFile => Some(QuickAction::Files { root: project.map(str::to_owned) }),
        QuickKind::Changes => project.map(|p| QuickAction::Changes { repo: p.to_owned() }),
        QuickKind::Log => project.map(|p| QuickAction::Log { repo: p.to_owned() }),
        _ => None,
    }
}

pub fn is_repo(repos: &std::collections::BTreeSet<String>, project: &str) -> bool {
    repos.contains(&core_vm::entities::dir_key(project))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavKey {
    Resume(String),
    More,
    Quick(QuickKind),
}

pub fn step(keys: &[NavKey], cur: Option<&NavKey>, back: bool) -> Option<NavKey> {
    if keys.is_empty() {
        return None;
    }
    let at = cur.and_then(|c| keys.iter().position(|k| k == c));
    let next = match (at, back) {
        (None, false) => 0,
        (None, true) => keys.len() - 1,
        (Some(i), false) => (i + 1) % keys.len(),
        (Some(i), true) => (i + keys.len() - 1) % keys.len(),
    };
    Some(keys[next].clone())
}

#[cfg(test)]
mod tests;
