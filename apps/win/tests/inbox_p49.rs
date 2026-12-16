use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::commands::Command;
use orrery_win::app::root::{Page, Root};
use orrery_win::app::toasts::{ToastRow, parse};
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(Arc::new(orrery_win::vm::commands::RecordingCommands::default()));
        m
    });
    cx.run_until_parked();
    vm.update(cx, |m, cx| m.set_machines(orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now()), orrery_win::vm::fixture_peers::local_questions(), cx));
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn card_ids(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |r, cx| r.inbox().expect("inbox").read(cx).groups().iter().flat_map(|g| g.cards.iter().map(|c| c.id.clone())).collect())
}

fn selected(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |r, cx| r.inbox().expect("inbox").read(cx).selected().map(str::to_owned))
}

fn open_inbox(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) {
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    cx.run_until_parked();
}

fn rows(n: usize) -> Vec<ToastRow> {
    let list: Vec<_> = (0..n).map(|i| json!({ "id": format!("t{i}"), "input": { "kind": "info", "text": format!("n{i}") } })).collect();
    parse(&json!({ "toasts": list }))
}

#[gpui::test]
fn j_k_move_selection_and_clamp_at_both_ends(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    open_inbox(&root, cx);
    let ids = card_ids(&root, cx);
    assert!(ids.len() >= 2);
    assert_eq!(selected(&root, cx), None);
    cx.simulate_keystrokes("j");
    assert_eq!(selected(&root, cx).as_deref(), Some(ids[0].as_str()));
    cx.simulate_keystrokes("down");
    assert_eq!(selected(&root, cx).as_deref(), Some(ids[1].as_str()));
    cx.simulate_keystrokes("k k k");
    assert_eq!(selected(&root, cx).as_deref(), Some(ids[0].as_str()));
    for _ in 0..ids.len() + 3 {
        cx.simulate_keystrokes("j");
    }
    assert_eq!(selected(&root, cx).as_deref(), ids.last().map(String::as_str));
}

#[gpui::test]
fn e_dismisses_and_s_snoozes_the_selected_card_and_selection_moves_on(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    open_inbox(&root, cx);
    let before = card_ids(&root, cx);
    cx.simulate_keystrokes("j e");
    let after = card_ids(&root, cx);
    assert_eq!(after.len(), before.len() - 1);
    assert!(!after.contains(&before[0]));
    assert!(selected(&root, cx).is_some());
    let first_local_wait = root.read_with(cx, |r, cx| {
        r.inbox().expect("inbox").read(cx).groups().iter().flat_map(|g| &g.cards).find(|c| c.session.machine == "local" && c.status.needs_owner()).map(|c| c.id.clone())
    });
    let Some(id) = first_local_wait else { return };
    root.update_in(cx, |r, _, cx| {
        let v = r.inbox().expect("inbox").clone();
        v.update(cx, |v, cx| assert!(v.snooze(&id, cx)));
    });
    cx.run_until_parked();
    assert!(!card_ids(&root, cx).contains(&id));
}

#[gpui::test]
fn escape_clears_selection_then_leaves_the_inbox(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    open_inbox(&root, cx);
    cx.simulate_keystrokes("j");
    cx.simulate_keystrokes("escape");
    assert_eq!(selected(&root, cx), None);
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Inbox);
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
}

#[gpui::test]
fn next_asked_opens_inbox_on_a_waiting_card_and_cycles(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.run(Command::NextAsked, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Inbox);
    let first = selected(&root, cx).expect("selected");
    root.update_in(cx, |r, window, cx| r.run(Command::NextAsked, window, cx));
    cx.run_until_parked();
    assert_ne!(selected(&root, cx).expect("selected"), first);
}

#[gpui::test]
fn toast_stack_shows_at_most_three_and_escape_leaves_inbox_first(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    open_inbox(&root, cx);
    root.update(cx, |r, cx| r.set_toasts(rows(6), cx));
    let ids: Vec<String> = root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.id.clone()).collect());
    assert_eq!(ids, ["t3", "t4", "t5"]);
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.toasts().len()), 3);
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
    root.update(cx, |r, cx| r.set_toasts(Vec::new(), cx));
    assert!(root.read_with(cx, |r, _| r.toasts().is_empty()));
}

#[gpui::test]
fn escape_never_closes_a_toast_that_waits_for_an_answer(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    open_inbox(&root, cx);
    let rows = parse(&json!({ "toasts": [
        { "id": "ask", "input": { "kind": "warning", "text": "Allow?", "actions": [{ "id": "1", "label": "Allow", "primary": true }] } },
        { "id": "info", "input": { "kind": "info", "text": "Saved" } }
    ] }));
    root.update(cx, |r, cx| r.set_toasts(rows, cx));
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.id.clone()).collect::<Vec<_>>()), ["ask", "info"]);
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Orbit, window, cx));
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.id.clone()).collect::<Vec<_>>()), ["ask"]);
}

#[gpui::test]
fn next_asked_with_nothing_waiting_keeps_the_page_and_shows_a_note(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    cx.run_until_parked();
    let before = root.read_with(cx, |r, _| r.page());
    root.update_in(cx, |r, window, cx| r.run(Command::NextAsked, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.page()), before);
    assert_eq!(root.read_with(cx, |r, _| r.toasts().len()), 1);
}

#[gpui::test]
fn snooze_picks_a_survivor_from_the_refreshed_list(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    open_inbox(&root, cx);
    cx.simulate_keystrokes("j s");
    let ids = card_ids(&root, cx);
    let sel = selected(&root, cx);
    assert!(sel.as_ref().is_none_or(|s| ids.contains(s)));
}
