use super::layout::{LocalLaunch, TabKind, ViewMode};
use super::view::WorkspaceView;
use crate::term::TerminalView;
use crate::vm::launch::LaunchAgent;
use gpui::{App, Entity};

pub(super) fn is_shell(l: &LocalLaunch) -> bool {
    l.agent == LaunchAgent::Shell && l.command.is_none() && !l.review
}

#[derive(Clone)]
pub struct CmdTarget {
    pub term: Option<Entity<TerminalView>>,
    pub shell: bool,
    pub cwd: Option<String>,
}

impl WorkspaceView {
    pub fn cmd_target(&self, cx: &App) -> Option<CmdTarget> {
        let tab = self.layout.active_tab()?;
        let term = self.terms.get(&tab.id).filter(|_| tab.mode == ViewMode::Terminal).map(|(t, _)| t.clone());
        let (shell, cwd) = match &tab.kind {
            TabKind::Local(l) => (is_shell(l), l.cwd.clone().or_else(|| term.as_ref().and_then(|t| t.read(cx).session().and_then(|s| s.marks().lock().cwd.clone())))),
            TabKind::Session(sid) => (false, self.vm.read(cx).state_of(sid).and_then(|(_, s)| s.terminal(sid)).and_then(|t| t.cwd.clone())),
            TabKind::Tool(_) => (false, self.active_cwd(cx)),
        };
        Some(CmdTarget { term, shell, cwd })
    }
}
