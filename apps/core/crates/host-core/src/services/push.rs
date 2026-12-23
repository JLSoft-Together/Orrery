use core_vm::derive::counts::folder_of;
use core_vm::derive::inbox_answer::{menu_sig, toast_options};
use core_vm::derive::remote_summary::question_of;
use serde_json::{json, Value};

use super::facts::Facts;
use crate::core::HostCore;
use crate::monitor::answer_menu;
use crate::term_hub::BoardPane;

pub const TAB_ID: &str = "native";

#[derive(Default)]
pub struct PushFeed {
    rev: u64,
    last: Option<Value>,
}

pub fn summary(rev: u64, facts: &Facts, panes: &[BoardPane], terminal_of: &dyn Fn(u32) -> Option<String>) -> Value {
    let mut out = Vec::new();
    for p in panes.iter().filter(|p| p.running) {
        let Some(id) = terminal_of(p.pid) else { continue };
        let term = facts.term(&id);
        let cwd = term.and_then(|t| t.cwd.as_deref());
        let agent = term.and_then(|t| t.provider.clone()).unwrap_or_default();
        let mut e = json!({ "key": p.id, "kind": "term", "sessionId": p.id, "state": "running", "terminalId": id, "agent": agent, "title": folder_of(cwd), "cwd": cwd, "snoozed": false });
        if let Some(q) = facts.items.iter().find(|i| i.terminal_id.as_deref() == Some(id.as_str()) && i.question.is_some()).and_then(|i| question_of(i.question.as_deref())) {
            e["question"] = json!(q);
        }
        if let Some(m) = p.menu.as_ref() {
            let am = answer_menu(&m.menu);
            if let Some(opts) = toast_options(&am) {
                e["menu"] = json!({ "sig": menu_sig(&am, &m.question), "items": opts.iter().map(|o| json!({ "index": o.index, "label": o.label })).collect::<Vec<_>>() });
            }
        }
        out.push(e);
    }
    json!({ "rev": rev, "tabs": [{ "id": TAB_ID, "key": TAB_ID, "name": "", "panes": out }] })
}

impl PushFeed {
    pub fn next(&mut self, facts: &Facts, panes: &[BoardPane], terminal_of: &dyn Fn(u32) -> Option<String>) -> Option<Value> {
        let mut v = summary(self.rev, facts, panes, terminal_of);
        let same = self.last.as_ref().is_some_and(|l| {
            let mut a = l.clone();
            a["rev"] = json!(0);
            let mut b = v.clone();
            b["rev"] = json!(0);
            a == b
        });
        if same {
            return None;
        }
        self.rev += 1;
        v["rev"] = json!(self.rev);
        self.last = Some(v.clone());
        Some(v)
    }
}

pub fn publish(core: &HostCore, facts: &Facts) {
    if !core.is_native() {
        return;
    }
    let service = core.workspace_service();
    service.tick();
    if service.pane_count() > 0 || service.ui_attached() {
        return;
    }
    let Some(remote) = core.remote() else { return };
    let vm = core.vm();
    let panes = vm.inputs().board.panes();
    let next = core.services().push_next(facts, &panes, &|pid| vm.terminal_of_pid(pid));
    if let Some(v) = next {
        remote.publish(&v);
    }
}

#[cfg(test)]
mod tests;
