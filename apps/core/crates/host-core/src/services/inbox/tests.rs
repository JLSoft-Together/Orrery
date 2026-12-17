use std::sync::Arc;

use serde_json::json;
use term_core::menu::{TermMenu, TermMenuItem, TermMenuKind};

use super::*;
use crate::menu_toast::parse_sync;
use crate::monitor::VmInputs;
use crate::services::facts::Term;
use crate::services::text::text;
use crate::term_hub::{BoardMenu, ScreenAsk};

fn menu(kind: TermMenuKind, n: u32) -> TermMenu {
    TermMenu {
        kind,
        agent: "claude",
        items: (1..=n).map(|i| TermMenuItem { index: i, label: format!("Choice {i}"), row: 2 + i as usize, selected: i == 1, checked: None, is_other: false, is_submit: false }).collect(),
        highlighted: Some(1),
        numbered: true,
        confident: true,
        first_row: 3,
        last_row: 3 + n as usize,
    }
}

fn pane(id: &str, pid: u32, question: &str, m: Option<TermMenu>) -> BoardPane {
    BoardPane { id: id.into(), pid, running: true, screen: ScreenAsk::Unread, menu: m.map(|menu| BoardMenu { menu, question: question.into(), since_ms: 1 }) }
}

fn facts() -> Facts {
    Facts { terminals: vec![Term { id: "t1".into(), cwd: Some("/w/app".into()), provider: Some("claude".into()), status: "waiting".into() }], waiting_covered: true, ..Facts::default() }
}

#[test]
fn a_menu_pane_becomes_a_menu_toast_entry_in_the_shape_the_queue_parses() {
    let t = text("en");
    let panes = vec![pane("pty-1", 10, "Run it?", Some(menu(TermMenuKind::Permission, 2))), pane("pty-2", 11, "", None)];
    let v = menu_payload(true, t, &facts(), &panes, &|pid| (pid == 10).then(|| "t1".to_owned()));
    let sync = parse_sync(&v).expect("parses");
    assert!(sync.enabled);
    assert_eq!(sync.entries.len(), 1);
    let e = &sync.entries[0];
    assert_eq!((e.pane_key.as_str(), e.title.as_str(), e.place.as_str(), e.terminal_id.as_deref()), ("pty-1", "Run it?", "app", Some("t1")));
    assert_eq!(e.options.as_ref().map(Vec::len), Some(2));
}

#[test]
fn a_menu_with_more_than_three_choices_or_no_question_still_gets_an_open_only_toast_with_a_kind_title() {
    let t = text("vi");
    let panes = vec![pane("pty-1", 10, "  ", Some(menu(TermMenuKind::Picker, 5)))];
    let v = menu_payload(true, t, &Facts::default(), &panes, &|_| None);
    let sync = parse_sync(&v).expect("parses");
    assert_eq!(sync.entries[0].title, "Chọn một mục");
    assert!(sync.entries[0].options.is_none());
    assert!(sync.entries[0].terminal_id.is_none());
}

#[test]
fn an_answer_needs_the_same_sig_a_live_pane_and_a_listed_choice() {
    let m = menu(TermMenuKind::Permission, 2);
    let p = pane("pty-1", 10, "Run it?", Some(m.clone()));
    let sig = menu_sig(&answer_menu(&m), "Run it?");
    assert_eq!(answer_keys_for(Some(p.clone()), &sig, 2), Ok(("pty-1".to_owned(), 1)));
    assert_eq!(answer_keys_for(Some(p.clone()), "stale", 2), Err("menu changed".into()));
    assert_eq!(answer_keys_for(Some(p.clone()), &sig, 3), Err("no such choice".into()));
    assert_eq!(answer_keys_for(None, &sig, 1), Err("no such pane".into()));
    let ended = BoardPane { running: false, ..p.clone() };
    assert_eq!(answer_keys_for(Some(ended), &sig, 1), Err("pane ended".into()));
    assert_eq!(answer_keys_for(Some(pane("pty-3", 1, "", None)), &sig, 1), Err("no menu on screen".into()));
}

#[test]
fn owner_notes_parse_and_malformed_ones_are_dropped() {
    let raw = json!({
        "t1": { "text": "Done with the migration", "level": "done", "at": "2026-12-16T01:00:00.000Z", "merged": 0 },
        "t2": { "text": "x", "level": "weird", "at": "now", "merged": 0 },
        "t3": 5
    });
    let notes = parse_notes(&raw);
    assert_eq!(notes.len(), 1);
    assert_eq!(notes["t1"].text, "Done with the migration");
    assert!(parse_notes(&json!(null)).is_empty());
}

#[test]
fn host_notes_merge_with_the_shell_context_and_a_removed_note_goes_away() {
    let inputs = Arc::new(VmInputs::default());
    let note = |text: &str| InboxNote { text: text.into(), level: core_vm::derive::inbox::NoteLevel::Info, at: "now".into(), merged: 0 };
    let shell = crate::monitor::InboxContext { notes: Some(HashMap::from([("tx".to_owned(), note("from shell"))])), ..Default::default() };
    inputs.set_inbox(shell.clone());
    inputs.set_host_notes(HashMap::from([("t1".to_owned(), note("agent"))]));
    let cur = inputs.inbox.lock().unwrap().clone();
    let n = cur.notes.as_ref().unwrap();
    assert_eq!((n.len(), n["t1"].text.as_str(), n["tx"].text.as_str()), (2, "agent", "from shell"));
    inputs.set_inbox(shell);
    assert_eq!(inputs.inbox.lock().unwrap().notes.as_ref().unwrap().len(), 2);
    inputs.set_host_notes(HashMap::new());
    let cur = inputs.inbox.lock().unwrap().clone();
    assert_eq!(cur.notes.as_ref().unwrap().len(), 1);
    assert!(cur.notes.as_ref().unwrap().contains_key("tx"));
}
