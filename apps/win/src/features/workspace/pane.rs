use super::layout::{Tab, TabKind, ToolTab, ViewMode};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::ui::tokens::shell::PaneHead;
use crate::vm::launch::LaunchAgent;
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::{project_name, session_status, session_title};
use gpui::{App, Div, FontWeight, SharedString, div, prelude::*};

pub struct TabInfo {
    pub label: SharedString,
    pub status: Option<Status>,
    pub machine: Option<String>,
    pub project: Option<String>,
    pub branch: Option<String>,
    pub lead: Icon,
    pub changes: Option<u32>,
}

pub fn shell_name() -> String {
    crate::vm::launch::shell_label(std::env::var("SHELL").ok().as_deref(), cfg!(windows))
}

pub fn tab_info(tab: &Tab, vm: &VmModel, cx: &App) -> TabInfo {
    let mut info = tab_info_raw(tab, vm, cx);
    if crate::vm::share::is_on(cx) {
        let named = matches!(&tab.kind, TabKind::Local(l) if l.name.is_some());
        if named || tab.session().is_some_and(|id| vm.state_of(id).is_some_and(|(_, s)| s.terminal(id).is_some())) {
            info.label = crate::vm::share::HIDDEN.into();
        }
        info.project = info.project.map(|_| crate::vm::share::HIDDEN.to_owned());
        info.branch = info.branch.map(|_| crate::vm::share::HIDDEN.to_owned());
        info.machine = info.machine.map(|_| crate::vm::share::HIDDEN.to_owned());
    }
    info
}

fn tab_info_raw(tab: &Tab, vm: &VmModel, cx: &App) -> TabInfo {
    if let Some((m, term)) = tab.session().and_then(|id| vm.state_of(id).and_then(|(m, s)| s.terminal(id).map(|t| (m, t)))) {
        let named = match &tab.kind {
            TabKind::Local(l) => l.name.clone(),
            _ => None,
        };
        return TabInfo {
            label: named.unwrap_or_else(|| session_title(term)).into(),
            status: Some(session_status(term)),
            machine: (!m.is_local()).then(|| m.name.clone()),
            project: term.cwd.as_deref().map(project_name),
            branch: term.git_branch.clone(),
            lead: Icon::Terminal,
            changes: term.diff.as_ref().map(|d| d.files).filter(|n| *n > 0 && m.is_local() && term.cwd.is_some()),
        };
    }
    match &tab.kind {
        TabKind::Tool(tool) => {
            let (key, lead, path) = match tool {
                ToolTab::Changes { repo } => ("tab.changes", Icon::Diff, repo),
                ToolTab::Files { root } => ("tab.files", Icon::File, root),
                ToolTab::Log { repo } => ("tab.log", Icon::Commit, repo),
            };
            TabInfo { label: t(cx, key), status: None, machine: None, project: Some(project_name(path)), branch: None, lead, changes: None }
        }
        TabKind::Local(l) => {
            let (label, lead) = match l.agent {
                _ if l.review => (t(cx, "tab.review"), Icon::Codex),
                LaunchAgent::Shell => (SharedString::from(shell_name()), Icon::Terminal),
                LaunchAgent::Claude => (t(cx, "sbar.claude"), Icon::Claude),
                LaunchAgent::Codex => (t(cx, "sbar.codex"), Icon::Codex),
            };
            let label = l.name.clone().map_or(label, SharedString::from);
            let project = l.cwd.as_deref().map(project_name).or_else(|| dirs::home_dir().map(|h| project_name(&h.to_string_lossy())));
            TabInfo { label, status: None, machine: None, project, branch: None, lead, changes: None }
        }
        TabKind::Session(_) => TabInfo { label: t(cx, "ws.sessionGone"), status: Some(Status::Stale), machine: None, project: None, branch: None, lead: Icon::Terminal, changes: None },
    }
}

pub fn tab_lead(info: &TabInfo, cx: &App) -> gpui::Svg {
    match info.status {
        Some(s) => kit::status_icon(s, cx),
        None => kit::icon(info.lead, Tone::Tertiary, cx),
    }
}

pub fn header_left(info: &TabInfo, cx: &App) -> Div {
    let place: SharedString = match &info.machine {
        Some(m) => SharedString::from(m.clone()),
        None => t_args(cx, "pane.local", &[("os", os_name().into())]),
    };
    let mut crumb = div().flex().items_center().gap(Space::XS).min_w_0().overflow_hidden().whitespace_nowrap().child(place);
    if let Some(p) = &info.project {
        crumb = crumb.child(kit::crumb_sep(cx)).child(kit::text(SharedString::from(p.clone()), PaneHead::TEXT, Tone::Primary, cx).font_weight(FontWeight::MEDIUM));
    }
    if let Some(b) = &info.branch {
        crumb = crumb.child(kit::crumb_sep(cx)).child(kit::icon(Icon::Branch, Tone::Tertiary, cx)).child(kit::truncate(SharedString::from(b.clone())));
    }
    crumb
}

pub fn mode_label(mode: ViewMode, cx: &App) -> (SharedString, SharedString, bool) {
    (t(cx, "pane.terminal"), t(cx, "pane.chat"), mode == ViewMode::Chat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::workspace::layout::TabId;
    use crate::vm::fixture::FixtureSource;
    use crate::vm::share::{self, MemoryShare};
    use gpui::AppContext;
    use std::sync::Arc;

    #[gpui::test]
    fn share_mode_hides_session_project_and_branch_in_tab_and_header(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx);
            share::install(Arc::new(MemoryShare::default()), cx);
        });
        let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
        cx.run_until_parked();
        let tab = Tab::new(TabId(1), TabKind::Session("t-log".into()));
        let real = cx.update(|cx| tab_info(&tab, vm.read(cx), cx));
        assert_eq!(real.label.as_ref(), "Update changelog");
        assert_eq!(real.branch.as_deref(), Some("master"));
        assert!(real.project.is_some());
        cx.update(|cx| assert!(share::toggle(cx)));
        let hidden = cx.update(|cx| tab_info(&tab, vm.read(cx), cx));
        assert_eq!(hidden.label.as_ref(), share::HIDDEN);
        assert_eq!(hidden.branch.as_deref(), Some(share::HIDDEN));
        assert_eq!(hidden.project.as_deref(), Some(share::HIDDEN));
        let gone = Tab::new(TabId(3), TabKind::Session("t-none".into()));
        assert_ne!(cx.update(|cx| tab_info(&gone, vm.read(cx), cx)).label.as_ref(), share::HIDDEN);
        let changes = Tab::new(TabId(2), TabKind::Tool(ToolTab::Changes { repo: "/work/secret-repo".into() }));
        let info = cx.update(|cx| tab_info(&changes, vm.read(cx), cx));
        assert_eq!(info.project.as_deref(), Some(share::HIDDEN));
        cx.update(|cx| assert!(!share::toggle(cx)));
        let back = cx.update(|cx| tab_info(&tab, vm.read(cx), cx));
        assert_eq!(back.label.as_ref(), "Update changelog");
        assert_eq!(cx.update(|cx| share::name(cx, "x")), "x");
    }
}
