use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notify::{Notification, RecordingNotifier};
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(Arc::new(orrery_win::vm::commands::RecordingCommands::default()));
        m
    });
    cx.run_until_parked();
    let mut services = Services::with_input(Arc::new(DevPaneInput::default()));
    services.git = Arc::new(SampleGitSource::default());
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn flip(
    vm: &gpui::Entity<VmModel>,
    hub: &mut orrery_win::app::notify_hub::NotifyHub,
    status: &str,
    why: &str,
    changed: u32,
    cx: &mut VisualTestContext,
) -> Vec<Notification> {
    let (status, why) = (status.to_owned(), why.to_owned());
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        for t in snap.terminals.iter_mut() {
            t.status = status.clone();
            t.waiting_for = Some(why.clone());
            t.diff = Some(orrery_win::vm::dto::GitDiffStat { files: changed, insertions: 1, deletions: 0 });
        }
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.update(|_, cx| hub.observe(vm.read(cx), false, cx))
}

fn set(cx: &mut VisualTestContext, id: &'static str, on: bool) {
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_flag(id, on)));
}

#[gpui::test]
fn per_kind_notification_switches_gate_the_desktop_notifications(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    let mut hub = orrery_win::app::notify_hub::NotifyHub::new(Arc::new(RecordingNotifier::default()));
    flip(&vm, &mut hub, "working", "", 0, cx);
    assert_eq!(flip(&vm, &mut hub, "waiting", "Bash", 0, cx).len(), 3);

    set(cx, "notifyWaiting", false);
    flip(&vm, &mut hub, "working", "", 0, cx);
    assert!(flip(&vm, &mut hub, "waiting", "Bash", 0, cx).is_empty());
    flip(&vm, &mut hub, "working", "", 0, cx);
    assert!(flip(&vm, &mut hub, "waiting", "permission: Bash", 0, cx).is_empty());

    set(cx, "notifyWaiting", true);
    flip(&vm, &mut hub, "working", "", 0, cx);
    assert_eq!(flip(&vm, &mut hub, "waiting", "permission: Bash", 0, cx).len(), 3);
}

#[test]
fn each_switch_gates_only_its_own_kinds() {
    use orrery_win::vm::notify::NotifyKind;
    use orrery_win::vm::prefs::Prefs;
    let mut p = Prefs::default();
    p.set_flag("notifyDone", false);
    assert!(!NotifyKind::Done.allowed(&p));
    assert!(NotifyKind::Waiting.allowed(&p) && NotifyKind::Security.allowed(&p) && NotifyKind::Error.allowed(&p));
    p.set_flag("notifyDone", true);
    p.set_flag("notifyWaiting", false);
    assert!(NotifyKind::Done.allowed(&p) && NotifyKind::Error.allowed(&p));
    assert!(!NotifyKind::Waiting.allowed(&p) && !NotifyKind::Security.allowed(&p));
}
