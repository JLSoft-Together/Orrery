use super::layout::TabKind;
use crate::vm::launch::LaunchAgent;
use crate::vm::model::VmModel;
use gpui::{App, Entity};

pub fn of_provider(provider: Option<&str>) -> LaunchAgent {
    if provider == Some("codex") { LaunchAgent::Codex } else { LaunchAgent::Claude }
}

pub fn probe(kind: &TabKind, vm: Entity<VmModel>) -> impl Fn(Option<u32>, &App) -> Option<LaunchAgent> + 'static {
    let kind = kind.clone();
    move |pid, cx| match &kind {
        TabKind::Local(l) if l.review => Some(LaunchAgent::Codex),
        TabKind::Local(l) if l.agent != LaunchAgent::Shell => Some(l.agent),
        TabKind::Local(_) => {
            let vm = vm.read(cx);
            let live = vm.state.terminals.iter().find(|t| t.ended_at.is_none() && t.provider.is_some() && pid.is_some_and(|p| t.pids().contains(&p)))?;
            Some(of_provider(live.provider.as_deref()))
        }
        TabKind::Session(id) => Some(of_provider(vm.read(cx).state_of(id).and_then(|(_, s)| s.terminal(id)).and_then(|t| t.provider.as_deref()))),
        TabKind::Tool(_) => None,
    }
}
