use super::rig::{ROOT, mount};
use core_vm::git_refs::{read_favorites, read_refs_view};
use gpui::TestAppContext;
use orrery_win::features::gitlog::{LogView, Op};
use orrery_win::ui::kit::MenuEntry;
use orrery_win::vm::git_log_sample::sample_hash;
use orrery_win::vm::git_remote;
use orrery_win::vm::prefs_store;
use serde_json::{Value, json};
use std::time::Duration;

const TO_TREE: &str = "tab tab tab tab tab tab tab tab tab tab tab";

#[gpui::test]
fn tab_reaches_the_tree_and_enter_filters_the_log(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    let ids: Vec<String> = r.read(|v, _| v.refs_rows().iter().map(|x| x.id().to_owned()).collect());
    assert_eq!(ids, ["head", "local", "r:refs/heads/main", "local/feat", "r:refs/heads/feat/a", "remote", "remote/origin", "r:refs/remotes/origin/main", "tags", "r:refs/tags/v1.0"]);
    r.keys(TO_TREE);
    r.keys("down down down enter");
    assert_eq!(r.branch().as_deref(), Some("refs/heads/main"));
    r.keys("enter");
    assert_eq!(r.branch(), None);
    r.keys("down left");
    assert!(r.read(|v, _| v.refs_rows().iter().all(|x| x.id() != "r:refs/heads/feat/a")));
    r.keys("right down left");
    r.keys("home space");
    assert_eq!(r.branch().as_deref(), Some("HEAD"));
}

#[gpui::test]
fn the_tooltip_tells_the_state_in_words(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    let tip = r.read(|v, cx| v.refs_rows().iter().find(|x| x.id() == "r:refs/heads/feat/a").and_then(|x| LogView::ref_tip(x, cx)));
    assert_eq!(tip.as_deref(), Some("feat/a, has an upstream, 2 ahead, 1 behind"));
}

#[gpui::test]
fn the_search_box_narrows_the_tree(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.act(|v, window, cx| v.search_refs(window, cx));
    r.cx.simulate_input("v1");
    r.settle();
    let refs = |r: &mut super::rig::Rig| r.read(|v, _| v.refs_rows().iter().filter(|x| x.id().starts_with("r:")).map(|x| x.id().to_owned()).collect::<Vec<_>>());
    assert_eq!(refs(&mut r), ["r:refs/tags/v1.0"]);
    r.cx.simulate_input("zzz");
    r.settle();
    assert!(refs(&mut r).is_empty());
}

#[gpui::test]
fn the_toolbar_works_by_keyboard_and_a_running_command_locks_the_rest(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/feat/a");
    r.keys("tab tab tab tab down");
    r.keys("enter");
    assert_eq!(r.hub.of(git_remote::FETCH), [json!(ROOT)]);
    r.act(|v, window, cx| {
        v.fetch(cx);
        assert_eq!(v.ops_busy(), Some(&Op::Fetch));
        let a = v.allowed();
        assert!(!(a.fetch || a.update || a.push || a.create || a.delete));
        v.fetch(cx);
        v.update_branch(cx);
        v.delete_branch(cx);
        v.open_push(window, cx);
        v.open_new_branch(window, cx);
        v.run_stash(orrery_win::features::gitlog::StashOp::Drop, "aaa", cx);
        assert!(v.push_form().is_none() && v.branch_form().is_none());
    });
    r.settle();
    assert_eq!(r.hub.of(git_remote::FETCH).len(), 2);
    assert!(r.hub.of(git_remote::BRANCH_UPDATE).is_empty() && r.hub.of(git_remote::BRANCH_DELETE).is_empty() && r.hub.stash_ops().is_empty());
    assert_eq!(r.notice(), Some(("Fetched all remotes.".into(), false)));
    r.keys("escape");
    assert_eq!(r.notice(), None);
}

#[gpui::test]
fn update_and_delete_send_the_picked_ref_but_never_the_current_branch(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/main");
    r.act(|v, _, cx| v.delete_branch(cx));
    r.settle();
    assert!(r.hub.of(git_remote::BRANCH_DELETE).is_empty());
    r.focus_ref("r:refs/heads/feat/a");
    r.hub.reply(git_remote::BRANCH_UPDATE, json!({ "ok": false, "error": "non-ff", "detail": "diverged" }));
    r.act(|v, _, cx| v.update_branch(cx));
    r.settle();
    assert_eq!(r.hub.of(git_remote::BRANCH_UPDATE), [json!({ "root": ROOT, "ref": "refs/heads/feat/a" })]);
    assert_eq!(r.notice(), Some(("feat/a cannot be fast-forwarded. diverged".into(), true)));
    r.hub.reply(git_remote::BRANCH_DELETE, json!({ "ok": false, "error": "cancelled" }));
    r.act(|v, _, cx| v.delete_branch(cx));
    r.settle();
    assert_eq!(r.hub.of(git_remote::BRANCH_DELETE), [json!({ "root": ROOT, "ref": "refs/heads/feat/a" })]);
    assert_eq!(r.notice(), None);
}

#[gpui::test]
fn the_more_menu_opens_by_key_and_changes_the_view(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/main");
    let off: Vec<String> = r.read(|v, cx| {
        v.refs_menu_entries(cx).into_iter().filter_map(|e| match e {
            MenuEntry::Item { id, disabled: true, .. } => Some(id.to_string()),
            _ => None,
        }).collect()
    });
    assert_eq!(off, ["compare", "delete"]);
    r.keys("tab tab tab tab up enter up enter");
    assert!(r.read(|v, _| v.refs_rows().iter().all(|x| x.id() != "tags")));
    let saved = r.read(|_, cx| prefs_store::try_get(cx).and_then(|p| p.log_refs_view.clone()));
    assert!(!read_refs_view(saved.as_deref()).tags);
}

#[gpui::test]
fn favorites_width_and_hiding_are_remembered(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/feat/a");
    r.act(|v, _, cx| v.toggle_favorite(cx));
    let saved = r.read(|_, cx| prefs_store::try_get(cx).and_then(|p| p.log_favorites.clone()));
    assert!(read_favorites(saved.as_deref(), ROOT, &[], false).contains("refs/heads/feat/a"));
    assert!(r.read(|v, _| v.picked().is_some_and(|p| p.favorite)));
    r.act(|v, _, cx| v.toggle_favorite(cx));
    assert!(!r.read(|v, _| v.picked().is_some_and(|p| p.favorite)));
    r.act(|v, _, cx| {
        v.set_refs_width(Some(250.0), cx);
        v.set_refs_width(Some(300.0), cx);
    });
    assert_eq!(r.read(|_, cx| prefs_store::try_get(cx).and_then(|p| p.log_refs.width)), None);
    r.cx.executor().advance_clock(Duration::from_millis(400));
    r.settle();
    assert_eq!(r.read(|_, cx| prefs_store::try_get(cx).and_then(|p| p.log_refs.width)), Some(300.0));
    r.act(|v, _, cx| v.toggle_refs(cx));
    assert!(!r.read(|v, cx| v.refs_open(cx)));
    r.settle();
}

#[gpui::test]
fn compare_shows_both_sides_swaps_and_restores_the_old_filter(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.act(|v, _, cx| v.set_branch(Some("refs/tags/v1.0".into()), cx));
    r.focus_ref("r:refs/heads/feat/a");
    r.act(|v, _, cx| v.compare(cx));
    r.settle();
    assert_eq!(r.read(|v, _| v.compared()), Some(("feat/a".into(), "main".into())));
    r.act(|v, _, cx| v.swap_compare(cx));
    r.settle();
    assert_eq!(r.read(|v, _| v.compared()), Some(("main".into(), "feat/a".into())));
    r.act(|v, _, cx| v.clear_compare(cx));
    r.settle();
    assert_eq!((r.branch().as_deref(), r.read(|v, _| v.compared())), (Some("refs/tags/v1.0"), None));
}

#[gpui::test]
fn navigate_loads_pages_until_the_commit_is_selected(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.act(|v, _, cx| v.filter_text("Merge", cx));
    r.settle();
    r.focus_ref("r:refs/tags/v1.0");
    r.act(|v, _, cx| v.navigate_to_ref(cx));
    r.settle();
    assert_eq!(r.read(|v, _| v.state().selected.clone()), Some(sample_hash(900)));
    assert_eq!(r.read(|v, _| (v.state().filters.text.clone(), v.notice().is_some())), (String::new(), false));
}

#[gpui::test]
fn stash_menu_lists_applies_pops_and_drops_by_key(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    assert_eq!(r.read(|v, _| v.stash().items.len()), 2);
    r.act(|v, window, cx| v.toggle_stash(window, cx));
    r.settle();
    r.keys("enter");
    assert_eq!(r.read(|v, _| v.stash().note.clone().map(|n| n.failed)), Some(false));
    r.keys("down shift-enter");
    r.hub.reply(git_remote::STASH, json!({ "ok": false, "error": "cancelled" }));
    r.keys("up delete");
    let ops: Vec<(String, String)> = [("apply", "aaa"), ("pop", "bbb"), ("drop", "aaa")].map(|(a, b)| (a.into(), b.into())).into();
    assert_eq!(r.hub.stash_ops(), ops);
    assert!(r.read(|v, _| v.stash().note.is_none()));
    r.hub.reply(git_remote::STASH, json!({ "ok": false, "error": "conflict" }));
    r.keys("enter");
    let note = r.read(|v, _| v.stash().note.clone().map(|n| (n.text.to_string(), n.failed)));
    assert!(note.is_some_and(|(t, failed)| failed && !t.contains("v112stash")));
    r.keys("escape");
    assert!(!r.read(|v, _| v.stash().open));
}

#[gpui::test]
fn closing_the_pane_while_commands_run_is_harmless(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.act(|v, window, cx| {
        v.open_push(window, cx);
        v.load_account(None, cx);
    });
    r.settle();
    r.act(|v, _, cx| v.submit_push(cx));
    let (weak, hub) = (r.view.downgrade(), r.hub.clone());
    let super::rig::Rig { view, cx, .. } = r;
    cx.update(|window, _| window.remove_window());
    drop(view);
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert!(weak.upgrade().is_none());
    assert_eq!(hub.of(git_remote::PUSH).len(), 1);
    assert!(hub.of(git_remote::PUSH)[0].get("force").unwrap_or(&Value::Null).is_null());
}
