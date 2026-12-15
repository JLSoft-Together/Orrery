use core_vm::derive::quota::QuotaWindowView;
use core_vm::derive::rail_tree::{AppPage, RailTree, TreeNode};
use core_vm::derive::statusbar::Cell;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AppPageDto {
    pub id: String,
    pub badge: Option<u32>,
}

impl From<&AppPage> for AppPageDto {
    fn from(p: &AppPage) -> Self {
        AppPageDto { id: p.id.to_owned(), badge: p.badge.map(|n| n as u32) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TreeNodeDto {
    pub id: String,
    pub kind: String,
    pub depth: u32,
    pub label: String,
    pub expandable: bool,
    pub folded: bool,
    pub live: bool,
    pub active: bool,
    pub sessions: u32,
    pub needs: u32,
    pub failed: u32,
    pub state: Option<String>,
    pub dot: Option<String>,
    pub tone: Option<u32>,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub age: Option<String>,
    pub branch: Option<String>,
    pub path: Option<String>,
    pub pane_key: Option<String>,
    pub tab_key: Option<String>,
    pub focused: bool,
}

impl From<&TreeNode> for TreeNodeDto {
    fn from(n: &TreeNode) -> Self {
        TreeNodeDto {
            id: n.id.clone(),
            kind: word!(&n.kind),
            depth: u32::from(n.depth),
            label: n.label.clone(),
            expandable: n.expandable,
            folded: n.folded,
            live: n.live,
            active: n.active,
            sessions: n.sessions as u32,
            needs: n.needs as u32,
            failed: n.failed as u32,
            state: n.state.as_ref().map(|s| word!(s)),
            dot: n.dot.map(str::to_owned),
            tone: n.tone,
            agent: n.agent.clone(),
            model: n.model.clone(),
            age: n.age.clone(),
            branch: n.branch.clone(),
            path: n.path.clone(),
            pane_key: n.pane_key.clone(),
            tab_key: n.tab_key.clone(),
            focused: n.focused,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailTreeDto {
    pub pages: Vec<AppPageDto>,
    pub nodes: Vec<TreeNodeDto>,
    pub sessions: u32,
    pub needs: u32,
}

impl From<&RailTree> for RailTreeDto {
    fn from(t: &RailTree) -> Self {
        RailTreeDto { pages: t.pages.iter().map(AppPageDto::from).collect(), nodes: t.nodes.iter().map(TreeNodeDto::from).collect(), sessions: t.sessions as u32, needs: t.needs as u32 }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QuotaWindowDto {
    pub key: String,
    pub used: f64,
    pub tone: String,
    pub resets_at: Option<f64>,
    pub full_at: Option<f64>,
}

impl From<&QuotaWindowView> for QuotaWindowDto {
    fn from(w: &QuotaWindowView) -> Self {
        QuotaWindowDto { key: w.key.as_str().to_owned(), used: w.used, tone: word!(&w.tone), resets_at: w.resets_at, full_at: w.full_at }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StatusCellDto {
    pub id: String,
    pub stale: bool,
    pub tone: Option<String>,
    pub text: Option<String>,
    pub count: Option<u32>,
    pub name: Option<String>,
    pub windows: Vec<QuotaWindowDto>,
    pub ready: Option<bool>,
}

impl From<&Cell> for StatusCellDto {
    fn from(c: &Cell) -> Self {
        StatusCellDto {
            id: word!(&c.id),
            stale: c.stale,
            tone: c.tone.as_ref().map(|t| word!(t)),
            text: c.text.clone(),
            count: c.count,
            name: c.name.map(str::to_owned),
            windows: c.windows.iter().map(QuotaWindowDto::from).collect(),
            ready: c.ready,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::derive::header::LimitLevel;
    use core_vm::derive::quota::QuotaKey;
    use core_vm::derive::rail::RailState;
    use core_vm::derive::rail_tree::TreeKind;
    use core_vm::derive::statusbar::CellId;

    fn node(kind: TreeKind) -> TreeNode {
        TreeNode {
            id: "s:1".into(),
            kind,
            depth: 3,
            label: "agent".into(),
            expandable: false,
            folded: false,
            live: true,
            active: true,
            sessions: 0,
            needs: 1,
            failed: 0,
            state: Some(RailState::Asked),
            dot: Some("asked"),
            tone: Some(4),
            agent: Some("claude".into()),
            model: None,
            age: Some("2m".into()),
            branch: None,
            path: None,
            pane_key: Some("p1".into()),
            tab_key: None,
            focused: true,
        }
    }

    #[test]
    fn a_tree_keeps_pages_nodes_and_counts() {
        let tree = RailTree { pages: vec![AppPage { id: "usage", badge: Some(2) }, AppPage { id: "disk", badge: None }], nodes: vec![node(TreeKind::Session), node(TreeKind::Worktree)], sessions: 5, needs: 1 };
        let dto = RailTreeDto::from(&tree);
        assert_eq!(dto.pages, vec![AppPageDto { id: "usage".into(), badge: Some(2) }, AppPageDto { id: "disk".into(), badge: None }]);
        assert_eq!((dto.sessions, dto.needs), (5, 1));
        let n = &dto.nodes[0];
        assert_eq!((n.kind.as_str(), n.depth, n.state.as_deref(), n.dot.as_deref(), n.tone), ("session", 3, Some("asked"), Some("asked"), Some(4)));
        assert_eq!((n.pane_key.as_deref(), n.model.clone(), n.focused), (Some("p1"), None, true));
        assert_eq!(dto.nodes[1].kind, "worktree");
    }

    #[test]
    fn a_status_cell_keeps_tone_count_and_quota_windows() {
        let cell = Cell {
            id: CellId::Claude,
            stale: true,
            tone: Some(LimitLevel::Warn),
            text: Some("72%".into()),
            count: None,
            name: Some("claude"),
            windows: vec![QuotaWindowView { key: QuotaKey::FiveHour, used: 72.0, tone: LimitLevel::Warn, resets_at: Some(10.0), full_at: None }],
            ready: None,
        };
        let dto = StatusCellDto::from(&cell);
        assert_eq!((dto.id.as_str(), dto.stale, dto.tone.as_deref(), dto.text.as_deref(), dto.name.as_deref()), ("claude", true, Some("warn"), Some("72%"), Some("claude")));
        assert_eq!(dto.windows, vec![QuotaWindowDto { key: "5h".into(), used: 72.0, tone: "warn".into(), resets_at: Some(10.0), full_at: None }]);
    }
}
