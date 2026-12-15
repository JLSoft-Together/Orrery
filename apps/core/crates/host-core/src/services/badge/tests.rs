use serde_json::json;

use super::*;
use crate::services::facts::Term;

pub fn item(id: &str, reason: &str, terminal: &str, question: Option<&str>) -> InboxItem {
    serde_json::from_value(json!({ "id": id, "reason": reason, "terminalId": terminal, "paneKey": format!("pane-{terminal}"), "stamp": format!("s-{id}"), "question": question })).unwrap()
}

fn step(state: &mut BadgeState, items: &[InboxItem], enabled: bool, focused: bool, quiet: bool) -> Option<(u32, bool)> {
    state.step(&BadgeIn { items, enabled, focused, quiet })
}

#[test]
fn counts_only_items_that_need_an_answer_and_flashes_on_a_fresh_one() {
    let mut s = BadgeState::default();
    let a = item("a", "menu", "t1", None);
    let done = item("d", "done", "t2", None);
    assert_eq!(step(&mut s, &[a.clone(), done.clone()], true, false, false), Some((1, false)));
    assert_eq!(step(&mut s, &[a.clone(), done.clone()], true, false, false), None);
    let b = item("b", "permission", "t3", None);
    assert_eq!(step(&mut s, &[a.clone(), b.clone()], true, false, false), Some((2, true)));
    assert_eq!(step(&mut s, &[a, b.clone(), item("c", "question", "t4", None)], true, true, false), Some((3, false)));
    assert_eq!(step(&mut s, &[b], true, false, false), Some((1, false)));
}

#[test]
fn a_fresh_item_does_not_flash_while_focused_or_quiet_and_the_first_frame_never_flashes() {
    let mut s = BadgeState::default();
    assert_eq!(step(&mut s, &[item("a", "menu", "t1", None)], true, false, false), Some((1, false)));
    assert_eq!(step(&mut s, &[item("a", "menu", "t1", None), item("b", "menu", "t2", None)], true, false, true), Some((2, false)));
}

#[test]
fn turning_the_badge_off_sends_zero_once_and_forgets_the_primed_state() {
    let mut s = BadgeState::default();
    let a = item("a", "menu", "t1", None);
    assert_eq!(step(&mut s, std::slice::from_ref(&a), true, false, false), Some((1, false)));
    assert_eq!(step(&mut s, std::slice::from_ref(&a), false, false, false), Some((0, false)));
    assert_eq!(step(&mut s, std::slice::from_ref(&a), false, false, false), None);
    assert_eq!(step(&mut s, std::slice::from_ref(&a), true, false, false), Some((1, false)));
}

fn facts(items: Vec<InboxItem>, terms: &[(&str, &str, &str)]) -> Facts {
    Facts {
        has_data: true,
        items: std::sync::Arc::new(items),
        terminals: terms.iter().map(|(id, cwd, status)| Term { id: (*id).into(), cwd: Some((*cwd).into()), provider: Some("claude".into()), status: (*status).into() }).collect(),
        ..Facts::default()
    }
}

#[test]
fn the_tray_lists_waiting_rows_with_masked_short_questions_and_counts() {
    let f = facts(
        vec![item("a", "question", "t1", Some("Deploy with token=abcdef123456 now?")), item("d", "done", "t2", None)],
        &[("t1", "/w/app", "waiting"), ("t2", "/w/other", "working"), ("t3", "/w/x", "error")],
    );
    let raw = tray_raw(&f);
    assert_eq!(raw["total"], 1);
    assert_eq!(raw["rows"][0]["id"], "t1");
    assert_eq!(raw["rows"][0]["agent"], "Claude");
    assert_eq!(raw["rows"][0]["project"], "app");
    assert!(!raw["rows"][0]["question"].as_str().unwrap().contains("abcdef123456"));
    assert_eq!(raw["running"], 1);
    assert_eq!(raw["errors"], 1);
}

#[test]
fn a_project_set_to_off_leaves_the_tray_and_the_counts() {
    let mut f = facts(vec![item("a", "menu", "t1", Some("Run?"))], &[("t1", "/w/app", "working")]);
    f.levels = core_vm::notify::level::parse_levels(Some(r#"{"/w/app":"off"}"#));
    let raw = tray_raw(&f);
    assert_eq!(raw["total"], 0);
    assert_eq!(raw["running"], 0);
}
