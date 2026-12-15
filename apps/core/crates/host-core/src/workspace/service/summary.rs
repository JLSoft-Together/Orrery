use core_vm::derive::inbox::RemoteInbox;
use core_vm::derive::rail::{pane_state, RailSession};
use core_vm::derive::remote_summary::{build_summary, summary_hash, PaneFacts, SummaryInput};
use core_vm::remote::menu::remote_menu_of;
use serde_json::Value;

use super::acts::Acts;
use super::extras::SummaryState;
use super::phone::is_snoozed;

pub fn facts_of(a: &Acts, p: &core_vm::workspace::Pane) -> PaneFacts {
    let sess = a.session_of(p);
    let rail_session = sess.as_ref().map(|s| RailSession { status: s.status.clone(), title: String::new(), branch: None, since: None, subagents: 0.0 });
    let state = if p.is_term() { pane_state(p, rail_session.as_ref()) } else { core_vm::derive::rail::RailState::Idle };
    PaneFacts {
        title: a.name_of(p, true),
        rail: state.as_str().to_owned(),
        busy: a.is_busy(p),
        subagents: 0.0,
        waiting_for: sess.as_ref().filter(|s| s.status == "waiting").and_then(|s| s.waiting_for.clone()),
        branch: sess.and_then(|s| s.git_branch),
    }
}

fn inbox_of(a: &Acts, key: &str) -> Option<RemoteInbox> {
    let v = a.io.inbox_of(key)?;
    serde_json::from_value(v).ok()
}

pub fn build(a: &Acts, st: &mut SummaryState) -> Value {
    let m = a.m.model();
    let facts = |p: &core_vm::workspace::Pane| facts_of(a, p);
    let inbox = |p: &core_vm::workspace::Pane| inbox_of(a, &p.key);
    let menu = |p: &core_vm::workspace::Pane| remote_menu_of(a.io.menu_of(&p.key).as_ref()).and_then(|m| serde_json::to_value(m).ok());
    let snoozed = |p: &core_vm::workspace::Pane| is_snoozed(a.io, &p.key);
    let input = SummaryInput { tabs: &m.tabs, panes: &m.panes, closed_count: m.closed_stack.len() as f64, facts: &facts, inbox: Some(&inbox), menu: Some(&menu), snoozed: Some(&snoozed) };
    if st.rev == 0 {
        st.rev = a.io.now_ms() / 1000;
    }
    let mut snap = build_summary(&input, st.rev as f64);
    let hash = summary_hash(&snap);
    if hash != st.hash {
        st.hash = hash;
        st.rev += 1;
        snap.rev = st.rev as f64;
    }
    let out = serde_json::to_value(&snap).unwrap_or(Value::Null);
    st.last = Some(out.clone());
    out
}

pub fn publish(a: &Acts, st: &mut SummaryState) -> bool {
    let before = st.hash.clone();
    let v = build(a, st);
    if st.hash == before {
        return false;
    }
    a.io.publish_summary(&v)
}
