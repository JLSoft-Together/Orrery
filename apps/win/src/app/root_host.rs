use super::host_ctx::{HostContexts, TermInfo, active_key, inbox_context, pane_specs, rail_context, usage_query};
use super::root::Root;
use crate::vm::tree::session_title;
use gpui::Context;

#[derive(Default)]
pub struct HostSent {
    rail: String,
    inbox: String,
    usage: String,
}

pub fn push(slot: &mut String, next: String, send: impl FnOnce(&str) -> bool) -> bool {
    if *slot == next {
        return false;
    }
    if !send(&next) {
        return false;
    }
    *slot = next;
    true
}

impl Root {
    pub(super) fn sync_host(&mut self, cx: &mut Context<Self>) {
        let Some(ctx) = cx.try_global::<HostContexts>().map(|c| c.0.clone()) else { return };
        let layout = self.workspace.read(cx).layout();
        let vm = self.vm.read(cx);
        let term_of = |id: &str| {
            vm.state.terminal(id).map(|t| TermInfo {
                preset: t.provider.clone().unwrap_or_else(|| "claude".into()),
                cwd: t.cwd.clone(),
                title: session_title(t),
                terminal_id: t.id.clone(),
            })
        };
        let specs = pane_specs(layout, &term_of);
        let active = active_key(layout);
        push(&mut self.host_sent.rail, rail_context(&specs, active.as_deref(), true), |j| ctx.set_rail(j));
        push(&mut self.host_sent.inbox, inbox_context(&specs), |j| ctx.set_inbox(j));
    }

    pub(super) fn sync_usage_query(&mut self, cx: &mut Context<Self>) {
        let Some(ctx) = cx.try_global::<HostContexts>().map(|c| c.0.clone()) else { return };
        let today = jiff::Zoned::now().date().to_string();
        push(&mut self.host_sent.usage, usage_query(&today), |j| ctx.set_usage(j));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payload_is_remembered_only_after_the_host_took_it() {
        let mut slot = String::new();
        assert!(!push(&mut slot, "a".into(), |_| false));
        assert!(slot.is_empty());
        assert!(push(&mut slot, "a".into(), |_| true));
        assert!(!push(&mut slot, "a".into(), |_| panic!("resent")));
        assert!(push(&mut slot, "b".into(), |j| j == "b"));
        assert_eq!(slot, "b");
    }
}
