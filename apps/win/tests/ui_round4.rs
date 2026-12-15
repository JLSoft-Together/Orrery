use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::model::{Confirm, Note};
use orrery_win::features::changes::{ChangesDeps, ChangesView, Menu};
use orrery_win::vm::comments::CommentTarget;
use orrery_win::vm::git::GitSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::Arc;

struct Rig {
    git: Arc<SampleGitSource>,
    input: Arc<DevPaneInput>,
    watcher: Arc<ManualWatcher>,
}

fn target(id: &str) -> CommentTarget {
    CommentTarget { session: SessionRef::new("local", id), title: format!("orrery / {id}") }
}

fn setup(cx: &mut TestAppContext, targets: Vec<CommentTarget>) -> (gpui::Entity<ChangesView>, Rig, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let rig = Rig { git: Arc::new(SampleGitSource::default()), input: Arc::new(DevPaneInput::default()), watcher: Arc::new(ManualWatcher::default()) };
    let deps = ChangesDeps {
        git: rig.git.clone(),
        watcher: rig.watcher.clone(),
        input: rig.input.clone(),
        notes: Arc::new(MemoryNoteStore::default()),
        targets: Rc::new(move |_| targets.clone()),
    };
    let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), deps, cx));
    vcx.run_until_parked();
    (view, rig, vcx)
}

const ROWS: &str = "apps/win/src/features/rail/rows.rs";

#[gpui::test]
fn stage_and_commit_only_on_click(cx: &mut TestAppContext) {
    let (view, rig, cx) = setup(cx, vec![]);
    assert!(rig.git.log().is_empty());
    view.update(cx, |v, cx| {
        assert_eq!(v.state().staged_count(), 1);
        v.toggle_stage(ROWS, cx);
    });
    cx.run_until_parked();
    assert_eq!(rig.git.log(), [format!("stage {ROWS}")]);
    view.update(cx, |v, cx| {
        assert_eq!(v.state().staged_count(), 2);
        v.commit(cx);
    });
    cx.run_until_parked();
    assert_eq!(rig.git.log().len(), 1);
    view.update(cx, |v, cx| {
        v.set_commit_message("Fix rail rows", cx);
        v.commit(cx);
    });
    cx.run_until_parked();
    assert_eq!(rig.git.log().last().map(String::as_str), Some("commit Fix rail rows"));
    view.read_with(cx, |v, _| {
        assert_eq!(v.state().note, Some(Note::Committed("1a2b3c4 Fix rail rows".into())));
        assert_eq!(v.state().staged_count(), 0);
    });
}

#[gpui::test]
fn destructive_actions_wait_for_confirm(cx: &mut TestAppContext) {
    let (view, rig, cx) = setup(cx, vec![]);
    view.update(cx, |v, cx| v.request_discard(ROWS, cx));
    view.read_with(cx, |v, _| assert!(matches!(v.state().confirm, Some(Confirm::DiscardFile(_)))));
    assert!(rig.git.log().is_empty());
    view.update(cx, |v, cx| v.cancel_pending(cx));
    view.update(cx, |v, cx| v.request_switch("feat/native-ui", cx));
    view.read_with(cx, |v, _| assert_eq!(v.state().confirm, Some(Confirm::SwitchBranch("feat/native-ui".into()))));
    assert!(rig.git.log().is_empty());
    view.update(cx, |v, cx| v.confirm_pending(cx));
    cx.run_until_parked();
    assert_eq!(rig.git.log(), ["switch feat/native-ui"]);
    view.update(cx, |v, cx| {
        v.select(ROWS, false, cx);
    });
    cx.run_until_parked();
    view.update(cx, |v, cx| v.hunk_action(0, orrery_win::vm::git::GitPatchAction::Discard, cx));
    view.read_with(cx, |v, _| assert!(matches!(v.state().confirm, Some(Confirm::DiscardHunk { hunk: 0, .. }))));
    assert_eq!(rig.git.log().len(), 1);
    view.update(cx, |v, cx| v.confirm_pending(cx));
    cx.run_until_parked();
    assert!(rig.git.log().last().is_some_and(|l| l.starts_with("apply Discard")));
}

#[gpui::test]
fn comments_send_to_agent_only_on_click(cx: &mut TestAppContext) {
    let (view, rig, cx) = setup(cx, vec![target("t1"), target("t2")]);
    let first = view.read_with(cx, |v, _| v.state().diff.rows.iter().position(|r| orrery_win::features::changes::model::is_code(r.kind)).expect("code row"));
    view.update_in(cx, |v, window, cx| {
        v.click_row(first, false, window, cx);
        v.click_row(first + 2, true, window, cx);
        v.set_comment_text("rename this loop", cx);
        v.save_comment(cx);
    });
    view.read_with(cx, |v, _| {
        let c = &v.state().comments[0];
        assert_eq!((c.start_line, c.end_line), (Some(40), Some(42)));
        assert_eq!(c.snippet.len(), 3);
        assert!(v.state().sel.is_none());
    });
    assert!(rig.input.sent().is_empty());
    view.update(cx, |v, cx| v.request_send(cx));
    let menu = view.read_with(cx, |v, _| v.menu().cloned());
    assert!(matches!(menu, Some(Menu::Targets(ref t)) if t.len() == 2));
    assert!(rig.input.sent().is_empty());
    view.update(cx, |v, cx| v.send_to(&target("t2"), cx));
    view.read_with(cx, |v, _| assert_eq!(v.state().note, Some(Note::Sending)));
    view.update(cx, |v, cx| v.send_to(&target("t2"), cx));
    cx.run_until_parked();
    let sent = rig.input.sent();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].starts_with("local/t2+Review notes") && sent[0].contains("rows.rs:40-42") && sent[0].contains("rename this loop"));
    view.read_with(cx, |v, _| {
        assert!(v.state().comments.is_empty());
        assert_eq!(v.state().note, Some(Note::Sent(1)));
    });
}

#[gpui::test]
fn watcher_ticks_refresh_and_side_panel_persists(cx: &mut TestAppContext) {
    let (view, rig, cx) = setup(cx, vec![]);
    view.read_with(cx, |v, _| assert_eq!(v.refresh_count(), 0));
    rig.watcher.fire();
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.refresh_count(), 1));
    rig.git.stage("/r", &["docs/notes.md".into()]).expect("stage");
    rig.watcher.fire();
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.state().change("docs/notes.md").is_some_and(|c| c.staged)));
    view.update(cx, |v, cx| {
        v.set_side_width(Some(300.0), cx);
        v.toggle_side(cx);
        v.toggle_wrap(cx);
    });
    cx.update(|_, cx| {
        let p = prefs_store::get(cx);
        assert_eq!(p.changes_side.width, Some(300.0));
        assert!(p.changes_side.collapsed && p.code_wrap);
    });
    view.update(cx, |v, cx| v.set_side_width(None, cx));
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).changes_side.width, None));
}
