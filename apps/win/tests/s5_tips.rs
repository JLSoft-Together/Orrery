use core_vm::update::tips::{TipAction, parse_tip_state};
use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::app::toasts::NOTE_TOAST_ID;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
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
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn tip(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |r, _| r.toasts().iter().find(|t| t.id == NOTE_TOAST_ID && t.input.text.starts_with("Tip: ")).map(|t| t.input.text.clone()))
}

fn mouse(root: &gpui::Entity<Root>, action: TipAction, times: usize, cx: &mut VisualTestContext) {
    for i in 0..times {
        root.update(cx, |r, cx| r.tips_mouse(action, 1_000.0 + i as f64, cx));
    }
}

fn stored(cx: &mut VisualTestContext) -> core_vm::update::tips::TipState {
    cx.update(|_, cx| parse_tip_state(prefs_store::get(cx).tips_state.as_deref()))
}

#[gpui::test]
fn third_mouse_use_shows_the_shortcut_once_and_saves_the_count(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    mouse(&root, TipAction::Split, 2, cx);
    assert_eq!(tip(&root, cx), None);
    mouse(&root, TipAction::Split, 1, cx);
    let text = tip(&root, cx).expect("tip");
    assert!(!text.contains("{keys}"), "{text}");
    assert_eq!(stored(cx).shown.get(TipAction::Split), Some(1.0));
}

#[gpui::test]
fn using_the_shortcut_marks_it_learned(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.run_cmd("wsSplit", window, cx));
    cx.run_until_parked();
    mouse(&root, TipAction::Split, 3, cx);
    assert_eq!(tip(&root, cx), None);
    assert_eq!(stored(cx).learned, vec![TipAction::Split]);
}

#[gpui::test]
fn switch_off_share_mode_and_dialogs_keep_tips_quiet(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_flag("tips", false)));
    mouse(&root, TipAction::NewTab, 3, cx);
    assert_eq!(tip(&root, cx), None);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_flag("tips", true)));
    root.update(cx, |r, cx| r.toggle_share(cx));
    mouse(&root, TipAction::NewTab, 3, cx);
    assert_eq!(tip(&root, cx), None);
    root.update(cx, |r, cx| r.toggle_share(cx));
    root.update_in(cx, |r, window, cx| r.run(orrery_win::app::commands::Command::Jump, window, cx));
    mouse(&root, TipAction::NewTab, 3, cx);
    assert_eq!(tip(&root, cx), None);
    assert_eq!(stored(cx).shown.get(TipAction::NewTab), None);
}

#[gpui::test]
fn workspace_changes_by_pointer_report_new_shells(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    for _ in 0..5 {
        ws.update_in(cx, |w, window, cx| w.new_shell(window, cx));
        cx.run_until_parked();
    }
    assert!(tip(&root, cx).is_some());
    assert_eq!(stored(cx).shown.get(TipAction::NewTab), Some(1.0));
}

#[gpui::test]
fn restoring_a_layout_does_not_count_and_a_note_toast_is_not_covered(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| w.new_shell(window, cx));
    cx.run_until_parked();
    for _ in 0..4 {
        ws.update_in(cx, |w, window, cx| {
            let mut saved = w.save_layout("x");
            let group = saved.groups[0].clone();
            saved.groups.push(group);
            w.restore_layout(&saved, window, cx);
        });
        cx.run_until_parked();
    }
    assert_eq!(stored(cx).shown.get(TipAction::Split), None);
    root.update(cx, |r, cx| r.note_toast("busy".into(), cx));
    mouse(&root, TipAction::Split, 3, cx);
    assert_eq!(tip(&root, cx), None);
    assert_eq!(stored(cx).shown.get(TipAction::Split), None);
}

#[gpui::test]
fn sweeping_variants_asks_core_once_in_the_background(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let fake = Arc::new(orrery_win::vm::channels::FakeChannels::default().with("ccm:dev-variant", serde_json::json!({ "ok": true })));
    let hub = fake.clone();
    cx.update(|_, cx| cx.set_global(orrery_win::vm::channels::ChannelHub(hub)));
    root.update(cx, |r, cx| r.sweep_variants(cx));
    cx.run_until_parked();
    assert_eq!(fake.calls(), vec![("ccm:dev-variant".to_owned(), vec![serde_json::json!({ "op": "sweep" })])]);
}
