use super::menu_ui::menu_row;
use super::rows::{RailRow, RowKind};
use super::view::{FolderOp, RailEvent, RailView};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit;
use crate::ui::tokens::shell::SideTree;
use crate::vm::machines::LOCAL_ID;
use crate::vm::project_order::{key, visible};
use core_vm::entities::dir_key;
use gpui::{AnyElement, App, ClipboardItem, Context, Div, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Stateful, Window, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectItem {
    AddProject,
    HomeShell,
    FoldAll,
    UnfoldAll,
    Open,
    NewSession,
    NewOnBranch,
    Shell,
    Changes,
    Log,
    CopyPath,
    CopyBranch,
    Reveal,
    MoveUp,
    MoveDown,
    Fold,
    Unfold,
}

impl ProjectItem {
    pub fn key(self) -> &'static str {
        match self {
            ProjectItem::AddProject => "rail.project.add",
            ProjectItem::HomeShell => "rail.machine.homeShell",
            ProjectItem::FoldAll => "rail.machine.foldAll",
            ProjectItem::UnfoldAll => "rail.machine.unfoldAll",
            ProjectItem::Open => "rail.project.open",
            ProjectItem::NewSession => "rail.project.newSession",
            ProjectItem::NewOnBranch => "rail.branch.newSession",
            ProjectItem::Shell => "rail.project.shell",
            ProjectItem::Changes => "rail.project.changes",
            ProjectItem::Log => "rail.project.log",
            ProjectItem::CopyPath => "rail.project.copyPath",
            ProjectItem::CopyBranch => "rail.branch.copy",
            ProjectItem::Reveal => "rail.project.reveal",
            ProjectItem::MoveUp => "rail.project.moveUp",
            ProjectItem::MoveDown => "rail.project.moveDown",
            ProjectItem::Fold => "rail.project.fold",
            ProjectItem::Unfold => "rail.project.unfold",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ProjectItem::AddProject | ProjectItem::NewSession | ProjectItem::NewOnBranch => Icon::Plus,
            ProjectItem::Open => Icon::Jump,
            ProjectItem::HomeShell | ProjectItem::Shell => Icon::Terminal,
            ProjectItem::Changes => Icon::Diff,
            ProjectItem::Log => Icon::History,
            ProjectItem::CopyPath | ProjectItem::CopyBranch => Icon::Copy,
            ProjectItem::Reveal => Icon::Folder,
            ProjectItem::MoveUp => Icon::ChevronUp,
            ProjectItem::MoveDown | ProjectItem::Unfold | ProjectItem::UnfoldAll => Icon::ChevronDown,
            ProjectItem::Fold | ProjectItem::FoldAll => Icon::ChevronRight,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowFacts {
    pub local: bool,
    pub open: bool,
    pub filtering: bool,
    pub has_path: bool,
    pub repo: bool,
    pub can_up: bool,
    pub can_down: bool,
    pub branch: bool,
    pub projects: usize,
}

fn put(items: &[(bool, ProjectItem)]) -> Vec<ProjectItem> {
    items.iter().filter(|(on, _)| *on).map(|(_, i)| *i).collect()
}

fn tidy(groups: Vec<Vec<ProjectItem>>) -> Vec<Vec<ProjectItem>> {
    groups.into_iter().filter(|g| !g.is_empty()).collect()
}

fn fold_item(f: &RowFacts) -> (bool, ProjectItem) {
    (!f.filtering, if f.open { ProjectItem::Fold } else { ProjectItem::Unfold })
}

pub fn machine_items(f: &RowFacts) -> Vec<Vec<ProjectItem>> {
    let folds = !f.filtering && f.projects > 0;
    tidy(vec![put(&[(f.local, ProjectItem::AddProject), (f.local, ProjectItem::HomeShell)]), put(&[(folds, ProjectItem::FoldAll), (folds, ProjectItem::UnfoldAll)])])
}

pub fn project_items(f: &RowFacts) -> Vec<Vec<ProjectItem>> {
    let here = f.local && f.has_path;
    tidy(vec![
        put(&[(true, ProjectItem::Open), (here, ProjectItem::NewSession), (here, ProjectItem::Shell), (here && f.repo, ProjectItem::Changes), (here && f.repo, ProjectItem::Log)]),
        put(&[(f.has_path, ProjectItem::CopyPath), (here, ProjectItem::Reveal)]),
        put(&[(f.can_up, ProjectItem::MoveUp), (f.can_down, ProjectItem::MoveDown), fold_item(f)]),
    ])
}

pub fn worktree_items(f: &RowFacts) -> Vec<Vec<ProjectItem>> {
    let here = f.local && f.has_path;
    let new = if f.branch { ProjectItem::NewOnBranch } else { ProjectItem::NewSession };
    tidy(vec![
        put(&[(here, new), (here, ProjectItem::Shell), (here && f.repo, ProjectItem::Changes), (here && f.repo, ProjectItem::Log)]),
        put(&[(f.branch, ProjectItem::CopyBranch), (here, ProjectItem::Reveal)]),
        put(&[fold_item(f)]),
    ])
}

struct RowMenu {
    title: SharedString,
    machine: String,
    path: String,
    branch: Option<String>,
    groups: Vec<Vec<ProjectItem>>,
}

impl RailView {
    pub fn project_menu_row(&self) -> Option<&str> {
        self.pmenu.as_ref().map(|(k, _)| k.as_str())
    }

    pub fn open_project_menu(&mut self, row_key: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = None;
        self.peek = None;
        self.pmenu = Some((row_key.to_owned(), at));
        cx.notify();
    }

    fn row_at(&self, row_key: &str) -> Option<(usize, &RailRow)> {
        self.rows.iter().enumerate().find(|(_, r)| r.key == row_key)
    }

    fn worktree_path(&self, machine: &str, project: &str, branch: Option<&str>, cx: &App) -> Option<String> {
        if machine != LOCAL_ID {
            return None;
        }
        let vm = self.vm.read(cx);
        if let Some(e) = branch.and_then(|b| vm.worktrees.table.of_main(project).into_iter().find(|e| e.branch.as_deref() == Some(b))) {
            return Some(e.path.clone());
        }
        let mut nodes = self.tree.machines.iter().filter(|m| m.info.id == machine).flat_map(|m| &m.projects).filter(|p| p.path == project).flat_map(|p| &p.worktrees);
        let node = nodes.find(|w| w.branch.as_deref() == branch)?;
        let cwd = node.sessions.iter().find_map(|s| vm.state.terminal(&s.id).and_then(|t| t.cwd.clone()).filter(|c| !c.is_empty()))?;
        Some(vm.worktrees.table.lookup(&cwd).map_or(cwd, |e| e.path.clone()))
    }

    fn is_repo(&self, path: &str, cx: &App) -> bool {
        let want = dir_key(path);
        self.vm.read(cx).worktrees.table.mains().iter().any(|m| dir_key(m) == want)
    }

    fn row_menu(&self, row_key: &str, cx: &App) -> Option<RowMenu> {
        let (ix, row) = self.row_at(row_key)?;
        let base = RowFacts { open: row.open, filtering: self.is_filtering(), ..Default::default() };
        match &row.kind {
            RowKind::Machine { id, name, .. } => {
                let projects = self.tree.machines.iter().find(|m| m.info.id == *id).map_or(0, |m| m.projects.len());
                let title = match name {
                    Some(n) => SharedString::from(crate::vm::share::name(cx, n)),
                    None => t_args(cx, "pane.local", &[("os", os_name().into())]),
                };
                let groups = machine_items(&RowFacts { local: id == LOCAL_ID, projects, ..base });
                Some(RowMenu { title, machine: id.clone(), path: String::new(), branch: None, groups })
            }
            RowKind::Project { name, machine, path, local } => {
                let vis = visible(&self.tree, machine);
                let pos = vis.iter().position(|k| *k == key(machine, path)).unwrap_or(0);
                let facts = RowFacts { local: *local, has_path: !path.is_empty(), repo: self.is_repo(path, cx), can_up: pos > 0, can_down: pos + 1 < vis.len(), ..base };
                Some(RowMenu { title: crate::vm::share::name(cx, name).into(), machine: machine.clone(), path: path.clone(), branch: None, groups: project_items(&facts) })
            }
            RowKind::Worktree { branch, .. } => {
                let (machine, project) = super::dnd::project_above(&self.rows, ix)?;
                let path = self.worktree_path(&machine, &project, branch.as_deref(), cx);
                let facts = RowFacts { local: machine == LOCAL_ID, has_path: path.is_some(), repo: self.is_repo(&project, cx), branch: branch.is_some(), ..base };
                let title = match branch {
                    Some(b) => SharedString::from(crate::vm::share::name(cx, b)),
                    None => t(cx, "rail.noBranch"),
                };
                Some(RowMenu { title, machine, path: path.unwrap_or_default(), branch: branch.clone(), groups: worktree_items(&facts) })
            }
            _ => None,
        }
    }

    pub fn row_menu_items(&self, row_key: &str, cx: &App) -> Vec<Vec<ProjectItem>> {
        self.row_menu(row_key, cx).map(|m| m.groups).unwrap_or_default()
    }

    pub fn pick_project(&mut self, row_key: &str, item: ProjectItem, window: &mut Window, cx: &mut Context<Self>) {
        self.pmenu = None;
        window.focus(&self.focus, cx);
        cx.notify();
        let Some(ix) = self.row_at(row_key).map(|(ix, _)| ix) else { return };
        let Some(RowMenu { machine, path, branch, .. }) = self.row_menu(row_key, cx) else { return };
        match item {
            ProjectItem::AddProject => cx.emit(RailEvent::AddProject),
            ProjectItem::HomeShell => cx.emit(RailEvent::HomeShell),
            ProjectItem::FoldAll | ProjectItem::UnfoldAll => self.fold_projects(&machine, item == ProjectItem::FoldAll, cx),
            ProjectItem::Open => cx.emit(RailEvent::OpenProject { machine, path }),
            ProjectItem::NewSession | ProjectItem::NewOnBranch => cx.emit(RailEvent::Folder(FolderOp::Session, path)),
            ProjectItem::Shell => cx.emit(RailEvent::Folder(FolderOp::Shell, path)),
            ProjectItem::Changes => cx.emit(RailEvent::Folder(FolderOp::Changes, path)),
            ProjectItem::Log => cx.emit(RailEvent::Folder(FolderOp::Log, path)),
            ProjectItem::MoveUp => self.shift_project(&machine, &path, -1, cx),
            ProjectItem::MoveDown => self.shift_project(&machine, &path, 1, cx),
            ProjectItem::Fold | ProjectItem::Unfold => self.fold(ix, cx),
            ProjectItem::CopyPath => cx.write_to_clipboard(ClipboardItem::new_string(path)),
            ProjectItem::CopyBranch => cx.write_to_clipboard(ClipboardItem::new_string(branch.unwrap_or_default())),
            ProjectItem::Reveal => {
                let p = std::path::Path::new(&path);
                if p.exists() {
                    cx.reveal_path(p);
                }
            }
        }
    }

    pub(super) fn row_menu_events(&self, el: Stateful<Div>, row: &RailRow, cx: &mut Context<Self>) -> Stateful<Div> {
        let (menu_key, hot_key) = (row.key.clone(), row.key.clone());
        el.on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_project_menu(&menu_key, ev.position, cx))).on_hover(cx.listener(move |this, on: &bool, _, cx| {
            if *on {
                this.hot = Some(hot_key.clone());
            } else if this.hot.as_ref() == Some(&hot_key) {
                this.hot = None;
            }
            cx.notify();
        }))
    }

    pub(super) fn row_more(&self, ix: usize, row: &RailRow, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let key = row.key.as_str();
        if self.hot.as_deref() != Some(key) && self.project_menu_row() != Some(key) {
            return None;
        }
        let key = key.to_owned();
        Some(self.more_button(ix, cx).on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
            cx.stop_propagation();
            this.open_project_menu(&key, ev.position(), cx);
        })))
    }

    pub(super) fn more_button(&self, ix: usize, cx: &App) -> Stateful<Div> {
        kit::icon_button(("rail-more", ix), Icon::More, cx).debug_selector(move || format!("rail.more.{ix}")).size(SideTree::STATUS_SLOT).flex_none().tooltip(kit::tip(t(cx, "rail.more")))
    }

    pub(super) fn project_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (row_key, at) = self.pmenu.clone()?;
        let menu = self.row_menu(&row_key, cx)?;
        let mut col = self.menu_column(menu.title, cx);
        let mut i = 0;
        for (g, group) in menu.groups.into_iter().enumerate() {
            if g > 0 {
                col = col.child(kit::menu_rule(cx));
            }
            for item in group {
                let k = row_key.clone();
                col = col.child(
                    menu_row(("rail-pmenu", i), item.icon(), t(cx, item.key()), false, cx)
                        .debug_selector(move || format!("rail.pmenu.{}", item.key()))
                        .on_click(cx.listener(move |this, _, window, cx| this.pick_project(&k, item, window, cx))),
                );
                i += 1;
            }
        }
        Some(kit::context_menu(at, col, cx))
    }

    pub(super) fn menu_column(&self, title: SharedString, cx: &mut Context<Self>) -> Div {
        div().flex().flex_col().on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_menu(cx))).child(kit::menu_section(title, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectItem::*;
    use super::*;

    #[test]
    fn a_local_machine_adds_projects_and_a_peer_only_folds() {
        let f = RowFacts { local: true, projects: 2, ..Default::default() };
        assert_eq!(machine_items(&f), [vec![AddProject, HomeShell], vec![FoldAll, UnfoldAll]]);
        assert_eq!(machine_items(&RowFacts { local: false, ..f }), [vec![FoldAll, UnfoldAll]]);
        assert_eq!(machine_items(&RowFacts { projects: 0, ..f }), [vec![AddProject, HomeShell]]);
        assert_eq!(machine_items(&RowFacts { filtering: true, ..f }), [vec![AddProject, HomeShell]]);
    }

    #[test]
    fn a_project_menu_shows_only_what_works_there() {
        let f = RowFacts { local: true, open: true, has_path: true, repo: true, can_down: true, ..Default::default() };
        assert_eq!(project_items(&f), [vec![Open, NewSession, Shell, Changes, Log], vec![CopyPath, Reveal], vec![MoveDown, Fold]]);
        assert_eq!(project_items(&RowFacts { repo: false, open: false, can_up: true, can_down: false, ..f }), [vec![Open, NewSession, Shell], vec![CopyPath, Reveal], vec![MoveUp, Unfold]]);
        assert_eq!(project_items(&RowFacts { local: false, can_down: false, ..f }), [vec![Open], vec![CopyPath], vec![Fold]]);
        assert_eq!(project_items(&RowFacts { has_path: false, can_down: false, filtering: true, ..f }), [vec![Open]]);
    }

    #[test]
    fn a_branch_menu_needs_a_folder_on_this_machine() {
        let f = RowFacts { local: true, open: true, has_path: true, repo: true, branch: true, ..Default::default() };
        assert_eq!(worktree_items(&f), [vec![NewOnBranch, Shell, Changes, Log], vec![CopyBranch, Reveal], vec![Fold]]);
        assert_eq!(worktree_items(&RowFacts { branch: false, repo: false, ..f }), [vec![NewSession, Shell], vec![Reveal], vec![Fold]]);
        assert_eq!(worktree_items(&RowFacts { local: false, has_path: false, ..f }), [vec![CopyBranch], vec![Fold]]);
    }
}
