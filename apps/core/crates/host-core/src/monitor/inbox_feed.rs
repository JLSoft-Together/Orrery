use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use core_store::model::TerminalStatus;
use core_store::TerminalSession;
use core_vm::derive::inbox::{inbox_items, InboxClash, InboxInput, InboxItem, InboxMenu, InboxNote, InboxPane, InboxReason};
use core_vm::derive::inbox_answer::{inbox_answer_plan, AnswerMenu, AnswerMenuItem, InboxAnswerEntry, InboxAnswerPlan, MenuKind};
use core_vm::entities::terminal_order;
use core_vm::state::MonitorState;
use serde::Deserialize;
use term_core::menu::{TermMenu, TermMenuKind};

use super::rail_feed::RailContext;
use crate::term_hub::{is_clear, BoardPane};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct InboxContext {
    pub loops: HashMap<String, String>,
    pub stuck: HashSet<String>,
    pub failed_roots: Vec<String>,
    pub done_unseen: HashSet<String>,
    pub notes: Option<HashMap<String, InboxNote>>,
    pub clashes: Vec<InboxClash>,
    pub panes: Vec<InboxPane>,
    pub pane_of: HashMap<String, String>,
    pub dismissed: HashMap<String, String>,
    pub snoozed: HashSet<String>,
}

impl InboxContext {
    pub fn parse(json: &str) -> Result<InboxContext, String> {
        serde_json::from_str(json).map_err(|e| format!("inbox context: {e}"))
    }
}

pub fn menu_kind(k: TermMenuKind) -> MenuKind {
    match k {
        TermMenuKind::Ask => MenuKind::Ask,
        TermMenuKind::AskMulti => MenuKind::AskMulti,
        TermMenuKind::Permission => MenuKind::Permission,
        TermMenuKind::Plan => MenuKind::Plan,
        TermMenuKind::Picker => MenuKind::Picker,
        TermMenuKind::CodexApproval => MenuKind::CodexApproval,
    }
}

pub fn answer_menu(m: &TermMenu) -> AnswerMenu {
    AnswerMenu {
        kind: menu_kind(m.kind),
        agent: m.agent.to_owned(),
        items: m.items.iter().map(|i| AnswerMenuItem { index: i64::from(i.index), label: i.label.clone(), row: i.row as i64, is_other: i.is_other, is_submit: i.is_submit }).collect(),
        numbered: m.numbered,
    }
}

pub fn terminal_of_pid(state: &MonitorState, pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let pid = u64::from(pid);
    let terms = || state.terminals.values();
    terms().find(|t| t.process_id == Some(pid)).or_else(|| terms().find(|t| t.parent_process_id == Some(pid))).map(|t| t.id.clone())
}

pub fn inbox_menus(state: &MonitorState, panes: &[BoardPane]) -> Vec<InboxMenu> {
    panes
        .iter()
        .filter(|p| p.running)
        .filter_map(|p| {
            let m = p.menu.as_ref()?;
            Some(InboxMenu { pane_key: p.id.clone(), terminal_id: terminal_of_pid(state, p.pid), question: m.question.clone(), since: m.since_ms as f64 })
        })
        .collect()
}

pub const IDLE_PREFIX: &str = "idle:";

pub fn is_idle_item(item: &InboxItem) -> bool {
    item.reason == InboxReason::Done && item.id.starts_with(IDLE_PREFIX)
}

pub fn idle_item(terminal_id: &str, since: &str, pane_key: &str) -> InboxItem {
    InboxItem {
        id: format!("{IDLE_PREFIX}{terminal_id}"),
        reason: InboxReason::Done,
        terminal_id: Some(terminal_id.to_owned()),
        pane_key: Some(pane_key.to_owned()),
        since: Some(since.to_owned()),
        stamp: format!("idle|{since}"),
        note: None,
        question: None,
        file: None,
        peer: None,
    }
}

pub type TurnOf<'a> = &'a dyn Fn(&str) -> Option<(TerminalStatus, Option<String>)>;

pub fn idle_items(panes: &HashMap<String, String>, turn_of: TurnOf<'_>) -> Vec<InboxItem> {
    panes
        .iter()
        .filter_map(|(id, pane)| match turn_of(id)? {
            (TerminalStatus::Idle, Some(since)) if !since.is_empty() => Some(idle_item(id, &since, pane)),
            _ => None,
        })
        .collect()
}

fn prefer(pane_of: &mut HashMap<String, String>, terminal: &str, key: &str, board: &[BoardPane]) {
    if !pane_of.contains_key(terminal) || board.iter().any(|b| b.id == key) {
        pane_of.insert(terminal.to_owned(), key.to_owned());
    }
}

pub fn pane_index(state: &MonitorState, ctx: &InboxContext, rail: Option<&RailContext>, board: &[BoardPane]) -> HashMap<String, String> {
    let mut pane_of: HashMap<String, String> = HashMap::new();
    for p in board {
        if let Some(t) = terminal_of_pid(state, p.pid) {
            pane_of.entry(t).or_insert_with(|| p.id.clone());
        }
    }
    for p in rail.map(|r| r.panes.as_slice()).unwrap_or_default() {
        if let Some(t) = p.terminal_id.as_ref() {
            prefer(&mut pane_of, t, &p.key, board);
        }
    }
    for (t, p) in &ctx.pane_of {
        prefer(&mut pane_of, t, p, board);
    }
    pane_of
}

pub fn build_inbox(state: &MonitorState, ctx: &InboxContext, rail: Option<&RailContext>, board: &[BoardPane], now_ms: i64) -> Vec<InboxItem> {
    let terminals: Vec<Arc<TerminalSession>> = terminal_order(&state.terminals).iter().filter_map(|id| state.terminals.get(id).cloned()).collect();
    let menus = inbox_menus(state, board);
    let pane_of = pane_index(state, ctx, rail, board);
    let find = |id: &str| pane_of.get(id).cloned();
    let snoozed = |id: &str| ctx.snoozed.contains(id) || state.snoozes.get(id).is_some_and(|s| s.until.0 > now_ms as f64);
    let input = InboxInput {
        terminals: &terminals,
        loops: &ctx.loops,
        stuck: &ctx.stuck,
        failed_roots: &ctx.failed_roots,
        done_unseen: &ctx.done_unseen,
        notes: ctx.notes.as_ref(),
        menus: &menus,
        clashes: &ctx.clashes,
        panes: &ctx.panes,
        pane_of: Some(&find),
        snoozed: Some(&snoozed),
        dismissed: &ctx.dismissed,
    };
    inbox_items(&input)
}

pub fn answer_plan(item: &InboxItem, pane: Option<&BoardPane>) -> Option<InboxAnswerPlan> {
    let entry = pane.and_then(|p| p.menu.as_ref()).map(|m| InboxAnswerEntry { menu: answer_menu(&m.menu), question: m.question.clone() });
    inbox_answer_plan(item, entry.as_ref(), pane.is_some_and(|p| p.running), is_clear(pane))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term_hub::{BoardMenu, ScreenAsk};
    use core_vm::derive::inbox_answer::InboxAnswerPlan;
    use term_core::menu::TermMenuItem;

    fn menu() -> TermMenu {
        TermMenu {
            kind: TermMenuKind::Permission,
            agent: "claude",
            items: vec![
                TermMenuItem { index: 1, label: "Yes".into(), row: 3, selected: true, checked: None, is_other: false, is_submit: false },
                TermMenuItem { index: 2, label: "No".into(), row: 4, selected: false, checked: None, is_other: false, is_submit: false },
            ],
            highlighted: Some(1),
            numbered: true,
            confident: true,
            first_row: 3,
            last_row: 4,
        }
    }

    fn state_with_pid(pid: u64) -> MonitorState {
        let mut st = MonitorState::default();
        let snap: core_store::MonitorSnapshot = serde_json::from_value(serde_json::json!({
            "protocolVersion": 1, "collectorStartedAt": "2026-12-15T00:00:00.000Z", "supportedClaudeVersion": "2.1.289",
            "terminals": [{ "id": "t1", "title": "App", "status": "waiting", "processId": pid, "statusSince": "2026-12-15T00:00:00.000Z", "waitingFor": "permission" }],
            "agents": [], "activity": []
        }))
        .unwrap();
        st.hydrate(&snap, &mut core_vm::frame::Changes::default());
        st
    }

    #[test]
    fn a_term_menu_becomes_an_answer_menu_with_the_same_keys() {
        let a = answer_menu(&menu());
        assert_eq!(a.kind, MenuKind::Permission);
        assert_eq!(a.items[1].index, 2);
        assert_eq!(a.items[1].row, 4);
        assert_eq!(a.agent, "claude");
    }

    #[test]
    fn a_hub_menu_turns_into_an_inbox_item_with_answer_options() {
        let st = state_with_pid(4242);
        let board = vec![BoardPane { id: "pty-1".into(), pid: 4242, running: true, screen: ScreenAsk::Menu, menu: Some(BoardMenu { menu: menu(), question: "Run it?".into(), since_ms: 1_000 }) }];
        let items = build_inbox(&st, &InboxContext::default(), None, &board, 0);
        let item = items.iter().find(|i| i.reason == InboxReason::Menu).expect("menu item");
        assert_eq!(item.pane_key.as_deref(), Some("pty-1"));
        assert_eq!(item.terminal_id.as_deref(), Some("t1"));
        match answer_plan(item, board.first()) {
            Some(InboxAnswerPlan::Options { options, .. }) => assert_eq!(options.len(), 2),
            other => panic!("{other:?}"),
        }
        let ended = BoardPane { running: false, ..board[0].clone() };
        assert!(answer_plan(item, Some(&ended)).is_none());
    }

    #[test]
    fn a_question_takes_text_only_on_a_screen_known_to_have_no_menu() {
        let item: InboxItem = serde_json::from_value(serde_json::json!({ "id": "i", "reason": "question", "terminalId": "t1", "paneKey": "pty-1", "stamp": "s" })).unwrap();
        let pane = |screen, menu| BoardPane { id: "pty-1".into(), pid: 1, running: true, screen, menu };
        assert!(matches!(answer_plan(&item, Some(&pane(ScreenAsk::Clear, None))), Some(InboxAnswerPlan::Text { .. })));
        assert!(answer_plan(&item, Some(&pane(ScreenAsk::Unread, None))).is_none());
        assert!(answer_plan(&item, Some(&pane(ScreenAsk::Unsure, None))).is_none());
        let seen = BoardMenu { menu: menu(), question: "Run it?".into(), since_ms: 1 };
        assert!(answer_plan(&item, Some(&pane(ScreenAsk::Menu, Some(seen)))).is_none());
        assert!(answer_plan(&item, None).is_none());
    }

    #[test]
    fn a_snoozed_terminal_does_not_ask() {
        let mut st = state_with_pid(1);
        let snoozes: core_store::extra::Dict<core_store::extra::SnoozeEntry> = serde_json::from_value(serde_json::json!({ "t1": { "until": 9e15 } })).unwrap();
        st.snoozes = snoozes;
        let items = build_inbox(&st, &InboxContext::default(), None, &[], 0);
        assert!(items.iter().all(|i| i.terminal_id.as_deref() != Some("t1")), "{items:?}");
        assert_eq!(terminal_of_pid(&st, 1).as_deref(), Some("t1"));
        assert!(terminal_of_pid(&st, 0).is_none());
    }

    #[test]
    fn an_idle_session_with_a_pane_becomes_an_item_tied_to_this_turn() {
        let mut st = MonitorState::default();
        let snap: core_store::MonitorSnapshot = serde_json::from_value(serde_json::json!({
            "protocolVersion": 1, "collectorStartedAt": "2026-12-15T00:00:00.000Z", "supportedClaudeVersion": "2.1.289",
            "terminals": [
                { "id": "t1", "title": "App", "status": "idle", "processId": 7, "statusSince": "2026-12-15T00:00:01.000Z" },
                { "id": "t2", "title": "No pane", "status": "idle", "processId": 8, "statusSince": "2026-12-15T00:00:02.000Z" },
                { "id": "t3", "title": "Busy", "status": "working", "processId": 9, "statusSince": "2026-12-15T00:00:03.000Z" }
            ],
            "agents": [], "activity": []
        }))
        .unwrap();
        st.hydrate(&snap, &mut core_vm::frame::Changes::default());
        let pane = |id: &str, pid| BoardPane { id: id.into(), pid, running: true, screen: ScreenAsk::Clear, menu: None };
        let panes = pane_index(&st, &InboxContext::default(), None, &[pane("pty-1", 7), pane("pty-3", 9)]);
        let turn = |id: &str| st.terminals.get(id).map(|t| (t.status, t.status_since.clone()));
        let items = idle_items(&panes, &turn);
        assert_eq!(items, vec![idle_item("t1", "2026-12-15T00:00:01.000Z", "pty-1")]);
        assert!(is_idle_item(&items[0]));
        assert!(idle_items(&panes, &|_| Some((TerminalStatus::Working, Some("s".into())))).is_empty());
        let tabs: InboxContext = serde_json::from_value(serde_json::json!({ "paneOf": { "t1": "t5", "t2": "t6" } })).unwrap();
        let mixed = pane_index(&st, &tabs, None, &[pane("pty-1", 7)]);
        assert_eq!((mixed["t1"].as_str(), mixed["t2"].as_str()), ("pty-1", "t6"));
        let known: InboxContext = serde_json::from_value(serde_json::json!({ "paneOf": { "t1": "pty-9" } })).unwrap();
        assert_eq!(pane_index(&st, &known, None, &[pane("pty-1", 7), pane("pty-9", 1)])["t1"], "pty-9");
        assert!(build_inbox(&st, &InboxContext::default(), None, &[pane("pty-1", 7)], 0).iter().all(|i| !is_idle_item(i)));
    }
}
