use gpui::{AppContext, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::agent::TurnReviewSheet;
use orrery_win::features::workspace::AgentTool;
use orrery_win::ui::kit::{SheetModel, SheetView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::git_log_sample::sample_hash;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

fn setup(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} is not on screen")).center();
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
}

fn preview() -> Value {
    let commits: Vec<Value> = (0..2).map(|i| json!({ "hash": sample_hash(i), "subject": format!("Change {i}") })).collect();
    json!({ "ok": true, "head": sample_hash(0), "local": "main", "remotes": ["origin"], "remote": "origin", "branch": "main",
        "upstream": true, "hasUpstream": true, "exists": true, "commits": commits, "more": false })
}

fn turn_fake() -> Arc<FakeChannels> {
    Arc::new(
        sample()
            .with("ccm:cp-state", json!({ "ok": true, "on": true, "list": [{ "id": "cp2", "at": 5, "label": "after:x" }] }))
            .with("ccm:cp-diff", json!({ "ok": true, "files": [{ "path": "src/a.rs", "status": "M", "added": 3, "removed": 1 }] }))
            .with("ccm:git-commit", json!({ "ok": true, "hash": "abcdef123456", "subject": "Fix" }))
            .with("ccm:git-push-preview", preview())
            .with("ccm:git-push", json!({ "ok": true })),
    )
}

fn calls(fake: &FakeChannels, channel: &str) -> Vec<Value> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).filter_map(|(_, a)| a.into_iter().next()).collect()
}

#[gpui::test]
fn commit_and_push_on_the_turn_sheet_opens_the_git_log_push_dialog(cx: &mut TestAppContext) {
    let fake = turn_fake();
    let (root, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.agent_tool(AgentTool::TurnReview, "t-rail".into(), window, cx));
    settle(cx);
    let sheet = root.read_with(cx, |r, _| r.dialog().cloned()).expect("dialog").downcast::<SheetView<TurnReviewSheet>>().unwrap_or_else(|_| panic!("sheet type"));
    sheet.update(cx, |v, cx| v.set_field("Fix login", cx));
    settle(cx);
    click(cx, "sheet-foot-push");
    assert_eq!(calls(&fake, "ccm:git-commit").len(), 1);
    assert!(calls(&fake, "ccm:git-push").is_empty());
    let asked = calls(&fake, "ccm:git-push-preview");
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0]["ref"], "refs/heads/main");
    click(cx, "log-push-go");
    let pushed = calls(&fake, "ccm:git-push");
    assert_eq!(pushed.len(), 1);
    assert_eq!((pushed[0]["ref"].clone(), pushed[0]["head"].clone(), pushed[0]["scan"].clone()), (json!("refs/heads/main"), json!(sample_hash(0)), json!(true)));
    let _ = sheet.read_with(cx, |v, _| v.model().id());
}

struct CleanGit;

impl orrery_win::vm::git::GitSource for CleanGit {
    fn status(&self, _: &str) -> Result<Vec<orrery_win::vm::git::GitFileChange>, orrery_win::vm::git::GitError> {
        Ok(Vec::new())
    }

    fn diff(&self, _: &str, _: &orrery_win::vm::git::GitFileChange) -> Result<String, orrery_win::vm::git::GitError> {
        Ok(String::new())
    }

    fn worktrees(&self, _: &str) -> Result<Vec<orrery_win::vm::git::GitWorktree>, orrery_win::vm::git::GitError> {
        Ok(Vec::new())
    }
}

#[gpui::test]
fn the_changes_push_button_hands_its_repo_to_the_shared_push_dialog(cx: &mut TestAppContext) {
    use orrery_win::features::changes::{ChangesDeps, ChangesView};
    use orrery_win::vm::notes::MemoryNoteStore;
    use orrery_win::vm::watch::ManualWatcher;
    use std::cell::RefCell;
    use std::rc::Rc;
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let deps = ChangesDeps { git: Arc::new(CleanGit), watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
    let (view, cx) = cx.add_window_view(|_, cx| ChangesView::new("/r/app".into(), deps, cx));
    let asked: Rc<RefCell<Vec<String>>> = Rc::default();
    let sink = asked.clone();
    view.update(cx, |v, _| v.set_open_push(Rc::new(move |repo, _| sink.borrow_mut().push(repo.to_owned()))));
    settle(cx);
    click(cx, "chg-push");
    assert_eq!(*asked.borrow(), vec!["/r/app".to_owned()]);
}

#[cfg(feature = "host")]
#[gpui::test]
fn a_confirm_dialog_older_than_the_core_deadline_closes_and_says_so(cx: &mut TestAppContext) {
    use host_core::facade::{Confirm, DialogKind};
    use orrery_win::host::bridge::{DIALOG_WAIT, UiCall, UiFlags};
    use std::sync::atomic::AtomicBool;
    let (root, cx) = setup(cx, Arc::new(sample()));
    let (calls, rx) = async_channel::unbounded();
    let flags = Arc::new(UiFlags { focused: AtomicBool::new(true), visible: AtomicBool::new(true) });
    root.update_in(cx, |r, window, cx| r.attach_host(rx, flags, window, cx));
    let (reply, answered) = std::sync::mpsc::channel();
    let ask = Confirm { title: "Push?".into(), detail: String::new(), buttons: vec!["Push".into(), "Cancel".into()], cancel: 1, kind: DialogKind::Warning };
    calls.try_send(UiCall::Confirm(ask, reply)).expect("queue");
    settle(cx);
    assert!(cx.has_pending_prompt());
    assert!(answered.try_recv().is_err());
    cx.executor().advance_clock(DIALOG_WAIT + Duration::from_secs(1));
    settle(cx);
    assert_eq!(answered.try_recv(), Ok(None));
    let toasts: Vec<String> = root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.input.text.clone()).collect());
    assert_eq!(toasts, vec!["A request waited too long for your answer and was cancelled.".to_owned()]);
    cx.simulate_prompt_answer("Push");
    settle(cx);
    assert_eq!(answered.try_iter().count(), 0);
}
