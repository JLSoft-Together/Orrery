use super::layout::{Tab, TabId, TabKind};
use super::view::{WorkspaceEvent, WorkspaceView};
use crate::vm::dto::Terminal;
use crate::vm::launch::LaunchAgent;
use crate::vm::model::VmModel;
use gpui::{App, Context, Entity};

pub fn of_provider(provider: Option<&str>) -> LaunchAgent {
    if provider == Some("codex") { LaunchAgent::Codex } else { LaunchAgent::Claude }
}

pub fn session_under(terminals: &[Terminal], pid: Option<u32>) -> Option<&Terminal> {
    let pid = pid?;
    terminals.iter().find(|t| t.ended_at.is_none() && t.pids().contains(&pid))
}

pub fn probe(kind: &TabKind, vm: Entity<VmModel>) -> impl Fn(Option<u32>, &App) -> Option<LaunchAgent> + 'static {
    let kind = kind.clone();
    move |pid, cx| match &kind {
        TabKind::Local(l) if l.review => Some(LaunchAgent::Codex),
        TabKind::Local(l) if l.agent != LaunchAgent::Shell => Some(l.agent),
        TabKind::Local(_) => {
            let live = session_under(&vm.read(cx).state.terminals, pid)?;
            Some(of_provider(live.provider.as_deref()))
        }
        TabKind::Session(id) => Some(of_provider(vm.read(cx).state_of(id).and_then(|(_, s)| s.terminal(id)).and_then(|t| t.provider.as_deref()))),
        TabKind::Tool(_) => None,
    }
}

impl WorkspaceView {
    pub(super) fn sync_hosted(&mut self, cx: &mut Context<Self>) {
        let found: Vec<(TabId, Option<String>)> = {
            let vm = self.vm.read(cx);
            let locals = self.layout.groups.iter().flat_map(|g| &g.tabs).filter(|t| matches!(t.kind, TabKind::Local(_)));
            locals
                .map(|t| {
                    let pid = self.terms.get(&t.id).and_then(|(term, _)| term.read(cx).shell_pid());
                    (t.id, session_under(&vm.state.terminals, pid).map(|s| s.id.clone()))
                })
                .collect()
        };
        let mut changed = false;
        for (id, session) in found {
            if self.layout.set_hosted(id, session) {
                self.chats.remove(&id);
                changed = true;
            }
        }
        if changed {
            cx.emit(WorkspaceEvent::Focused(self.active_session()));
        }
    }

    pub(super) fn hosted_cwd(&self, tab: &Tab, cx: &App) -> Option<String> {
        self.vm.read(cx).state.terminal(tab.hosted.as_deref()?)?.cwd.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::super::layout::LocalLaunch;
    use super::*;
    use crate::vm::cmd_history::agent_inside;
    use gpui::{AppContext, TestAppContext};

    fn found(provider: Option<&str>, ended: bool, cx: &mut TestAppContext) -> Option<LaunchAgent> {
        let vm = cx.new(|_| VmModel::empty());
        let t = Terminal { id: "t".into(), provider: provider.map(Into::into), ended_at: ended.then(|| "2026-12-29T16:53:55Z".into()), process_id: Some(77), parent_process_id: Some(42), ..Default::default() };
        assert_eq!(agent_inside(std::slice::from_ref(&t), Some(42)), !ended);
        vm.update(cx, |m, _| m.state.terminals.push(t));
        let probe = probe(&TabKind::Local(LocalLaunch::shell()), vm);
        cx.update(|cx| {
            assert_eq!(probe(Some(43), cx), None);
            assert_eq!(probe(None, cx), None);
            probe(Some(42), cx)
        })
    }

    #[gpui::test]
    fn a_claude_session_without_provider_is_found_under_the_shell(cx: &mut TestAppContext) {
        assert_eq!(found(None, false, cx), Some(LaunchAgent::Claude));
        assert_eq!(found(Some("codex"), false, cx), Some(LaunchAgent::Codex));
        assert_eq!(found(None, true, cx), None);
    }
}
