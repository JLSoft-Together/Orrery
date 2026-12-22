use super::*;
use crate::vm::fixture::FixtureSource;
use gpui::TestAppContext;

#[gpui::test]
async fn fixture_source_fills_model(cx: &mut TestAppContext) {
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    vm.read_with(cx, |m, _| {
        assert_eq!(m.conn, Conn::Fixture);
        assert!(m.received);
        assert_eq!(m.tree.session_count, 3);
        assert_eq!(m.screens.len(), 2);
    });
}

#[gpui::test]
fn batch_coalesces_into_one_notify(cx: &mut TestAppContext) {
    let vm = cx.new(|_| VmModel::empty());
    let notified = std::rc::Rc::new(std::cell::Cell::new(0));
    let n = notified.clone();
    let _sub = cx.update(|cx| cx.observe(&vm, move |_, _| n.set(n.get() + 1)));
    vm.update(cx, |m, cx| {
        let snap = crate::vm::fixture::snapshot(jiff::Timestamp::now());
        m.apply_batch(vec![SourceMsg::Conn(Conn::Live), SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
    assert_eq!(notified.get(), 1);
    vm.read_with(cx, |m, _| assert_eq!(m.conn, Conn::Live));
}

#[gpui::test]
fn rename_and_dismiss_patch_locally_and_send(cx: &mut TestAppContext) {
    let vm = cx.new(|_| VmModel::empty());
    let rec = Arc::new(crate::vm::commands::RecordingCommands::default());
    let now = jiff::Timestamp::now();
    let mut snap = crate::vm::fixture::snapshot(now);
    snap.terminals[2].ended_at = Some(now.to_string());
    vm.update(cx, |m, cx| {
        m.set_commands(rec.clone());
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
        assert!(m.rename("t-rail", " Rail fix ", cx));
        assert!(!m.rename("nope", "x", cx));
        assert!(!m.dismiss("t-rail", cx));
        assert!(m.dismiss("t-log", cx));
    });
    vm.read_with(cx, |m, _| {
        assert_eq!(m.state.terminal("t-rail").and_then(|t| t.alias.as_deref()), Some("Rail fix"));
        assert!(m.state.terminal("t-log").is_none());
        assert!(m.tree.sessions().any(|(_, _, _, s)| s.title == "Rail fix"));
    });
    assert_eq!(rec.sent().len(), 2);
}

#[test]
fn tick_is_fast_only_for_young_sessions() {
    assert_eq!(tick_interval(Some(5)), FAST_TICK);
    assert_eq!(tick_interval(Some(120)), SLOW_TICK);
    assert_eq!(tick_interval(None), SLOW_TICK);
}

#[gpui::test]
fn machines_join_tree_and_idle_tick_is_silent(cx: &mut TestAppContext) {
    let vm = cx.new(|_| VmModel::empty());
    let now = jiff::Timestamp::now();
    vm.update(cx, |m, cx| {
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(crate::vm::fixture::snapshot(now)))])], cx);
        m.set_machines(crate::vm::fixture_peers::peers(now), crate::vm::fixture_peers::local_questions(), cx);
    });
    let notified = std::rc::Rc::new(std::cell::Cell::new(0));
    let n = notified.clone();
    let _sub = cx.update(|cx| cx.observe(&vm, move |_, _| n.set(n.get() + 1)));
    vm.update(cx, |m, cx| m.tick(cx));
    cx.run_until_parked();
    assert!(notified.get() <= 1);
    vm.update(cx, |m, cx| m.set_git(Arc::new(crate::vm::git_sample::SampleGitSource::default()), cx));
    cx.run_until_parked();
    vm.read_with(cx, |m, _| assert!(m.worktrees.table.lookup("/Users/dev/work/orrery-wt/fix-crop").is_some()));
    vm.read_with(cx, |m, _| {
        assert_eq!(m.tree.machines.len(), 3);
        assert_eq!(m.state_of("t-crop").map(|(i, _)| i.id.as_str()), Some("mac-mini"));
        assert_eq!(m.state_of("t-rail").map(|(i, _)| i.id.as_str()), Some("local"));
        assert!(m.questions_of("mac-mini").is_some_and(|q| q.contains_key("t-crop")));
    });
}

#[gpui::test]
fn stop_job_only_sends_for_a_known_unfinished_job(cx: &mut TestAppContext) {
    let vm = cx.new(|_| VmModel::empty());
    let rec = Arc::new(crate::vm::commands::RecordingCommands::default());
    vm.update(cx, |m, _| {
        m.set_commands(rec.clone());
        m.state.jobs = serde_json::from_value(serde_json::json!([{ "id": "aaaa", "state": "blocked" }, { "id": "bbbb", "state": "done" }])).unwrap();
        assert!(m.stop_job("aaaa"));
        assert!(!m.stop_job("bbbb"));
        assert!(!m.stop_job("zzzz"));
    });
    assert_eq!(rec.sent(), [crate::vm::commands::CoreCommand::JobStop { id: "aaaa".into() }]);
}
