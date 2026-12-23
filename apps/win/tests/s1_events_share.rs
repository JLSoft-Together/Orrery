use super::rail_orca4_support;
use super::w8_support;

use core_vm::motion::Mode;
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use orrery_win::features::gitremote::GitRemoteView;
use orrery_win::features::gitremote::data::CiState;
use orrery_win::features::rail::rows::RowKind;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::ui::theme::ThemeId;
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::channels::{ChannelHub, FakeChannels, forwarded, publish};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::git::GitWorktree;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::worktrees::WorktreeTable;
use orrery_win::vm::ci_board::{self as board, BoardCi};
use orrery_win::vm::share::{self, MemoryShare};
use orrery_win::window::main_win::install_globals;
use rail_orca4_support::{key_of, rail_of, stage};
use serde_json::{Value, json};
use std::sync::Arc;
use w8_support::{Script, install};

const ROOT: &str = "/r/app";
const BRANCH: &str = "feat/add-thing";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn done(root: &str, branch: &str, sha: &str, state: &str) -> Value {
    json!({ "type": "ci.done", "root": root, "branch": branch, "sha": sha, "pr": 7, "state": state, "failed": [], "url": "https://github.com/o/r/pull/7" })
}

#[test]
fn the_core_ci_event_reaches_the_views() {
    assert!(forwarded("ccm:gh-event"));
}

#[gpui::test]
fn a_ci_event_updates_the_open_panel_and_ignores_other_targets(cx: &mut TestAppContext) {
    let hub = Script::new();
    let state = Arc::new(parking_lot::Mutex::new("pending"));
    let answer = state.clone();
    hub.when(move |ch, a| match (ch, a["op"].as_str()) {
        ("ccm:gh-pr", Some("find")) => Some(json!({ "ok": true, "pr": { "number": 7, "title": "T", "url": "https://github.com/o/r/pull/7", "state": "open", "head": BRANCH, "headSha": SHA, "base": "main" } })),
        ("ccm:gh-ci", Some("status")) => Some(json!({ "ok": true, "state": *answer.lock(), "sha": SHA, "runs": [] })),
        ("ccm:gh-ci", Some("watch")) => Some(json!({ "ok": true, "watch": "added" })),
        _ => None,
    });
    install(cx, hub.clone());
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| v.set_branch(Some(BRANCH.into()), cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.watching(), Some(SHA)));
    hub.clear();

    for other in [done("/r/else", BRANCH, SHA, "failure"), done(ROOT, "main", SHA, "failure"), done(ROOT, BRANCH, "ffff", "failure"), json!({ "type": "ci.done" })] {
        cx.update(|cx| publish("ccm:gh-event", other, cx));
        cx.run_until_parked();
    }
    assert!(hub.ops("ccm:gh-ci").is_empty());
    view.read_with(cx, |v, _| assert_eq!(v.ci().map(|c| c.state), Some(CiState::Pending)));

    *state.lock() = "failure";
    cx.update(|cx| publish("ccm:gh-event", done("/r/app/", BRANCH, SHA, "failure"), cx));
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-ci"), ["status"]);
    view.read_with(cx, |v, _| assert_eq!((v.ci().map(|c| c.state), v.watching()), (Some(CiState::Failure), None)));
    cx.update(|cx| assert_eq!(board::state_of(cx, ROOT, BRANCH), Some(BoardCi::Failure)));
}

#[gpui::test]
fn a_ci_event_draws_the_rail_chip_at_once(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    let key = key_of(&rail, cx, |k| matches!(k, RowKind::Worktree { branch: Some(_), .. }));
    let (repo, branch) = board::worktree_key(&key).map(|(r, b)| (r.to_owned(), b.to_owned())).unwrap();
    assert!(cx.debug_bounds("w8-rail-ci").is_none());
    cx.update(|_, cx| publish("ccm:gh-event", done(&repo, &branch, SHA, "success"), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("w8-rail-ci").is_some());
    cx.update(|_, cx| publish("ccm:gh-event", done(&repo, &branch, SHA, "neutral"), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("w8-rail-ci").is_none());
}

#[gpui::test]
fn share_mode_blocks_the_rail_rename_that_would_show_the_title(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    cx.update(|_, cx| share::install(Arc::new(MemoryShare::default()), cx));
    cx.update(|window, cx| rail.update(cx, |r, cx| r.start_rename("t-rail", window, cx)));
    assert_eq!(rail.read_with(cx, |r, _| r.renaming().map(str::to_owned)), Some("t-rail".to_owned()));
    cx.update(|_, cx| assert!(share::toggle(cx)));
    cx.update(|_, cx| rail.update(cx, |r, cx| r.cancel_rename(cx)));
    cx.update(|window, cx| rail.update(cx, |r, cx| r.start_rename("t-rail", window, cx)));
    assert!(rail.read_with(cx, |r, _| r.renaming().is_none()));
}

fn tele(quiet_on: bool) -> Value {
    json!({
        "configured": true, "keychain": true, "enabled": true, "receiving": false, "owner": {"id": 1, "name": "Jin"},
        "quiet": {"enabled": quiet_on, "from": "23:00", "to": "07:00"},
        "summary": {"enabled": true, "at": "21:00"},
        "brief": {"morning": false, "hours": 0}
    })
}

fn settings(cx: &mut TestAppContext, state: Value) -> (Arc<FakeChannels>, &mut gpui::VisualTestContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:telegram-state", state.clone()).with("ccm:phone-state", json!({})).with("ccm:telegram-set", json!({"ok": true, "state": state})));
    let hub = fake.clone();
    cx.update(|cx| {
        install_globals(&orrery_win::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(hub));
    });
    let (_view, vcx) = cx.add_window_view(move |_, cx| SettingsView::new(SettingsPage::Notify, Vec::new(), AboutInfo::default(), cx));
    vcx.simulate_resize(size(px(1400.0), px(6000.0)));
    vcx.run_until_parked();
    for id in ["k1-notify-tele", "k1-tele-more"] {
        let at = vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn")).center();
        vcx.simulate_click(at, Modifiers::none());
        vcx.run_until_parked();
    }
    (fake, vcx)
}

fn pressed(fake: &FakeChannels, cx: &mut gpui::VisualTestContext, id: &'static str) -> Value {
    let before = fake.called("ccm:telegram-set");
    let at = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:telegram-set"), before + 1, "{id}");
    fake.calls().into_iter().rev().find(|(c, _)| c == "ccm:telegram-set").unwrap().1[0].clone()
}

#[gpui::test]
fn telegram_quiet_summary_and_brief_send_whole_objects(cx: &mut TestAppContext) {
    let (fake, cx) = settings(cx, tele(true));
    assert_eq!(pressed(&fake, cx, "w9-tele-quiet"), json!({"quiet": {"enabled": false, "from": "23:00", "to": "07:00"}}));
    assert_eq!(pressed(&fake, cx, "w9-tele-quiet-from-up"), json!({"quiet": {"enabled": true, "from": "23:30", "to": "07:00"}}));
    assert_eq!(pressed(&fake, cx, "w9-tele-quiet-to-down"), json!({"quiet": {"enabled": true, "from": "23:00", "to": "06:30"}}));
    assert_eq!(pressed(&fake, cx, "w9-tele-summary-at-up"), json!({"summary": {"enabled": true, "at": "21:30"}}));
    assert_eq!(pressed(&fake, cx, "w9-tele-brief-morning"), json!({"brief": {"morning": true, "hours": 0}}));
    assert_eq!(pressed(&fake, cx, "w9-tele-brief-2"), json!({"brief": {"morning": false, "hours": 2}}));
    assert_eq!(fake.called("ccm:telegram-test"), 0);
}

#[gpui::test]
fn telegram_options_follow_what_core_reports(cx: &mut TestAppContext) {
    let (_fake, cx) = settings(cx, tele(false));
    assert!(cx.debug_bounds("w9-tele-quiet").is_some());
    assert!(cx.debug_bounds("w9-tele-quiet-from-up").is_none());
}

#[gpui::test]
fn telegram_without_the_options_in_state_draws_none(cx: &mut TestAppContext) {
    let (_fake, cx) = settings(cx, json!({"configured": true, "keychain": true, "quiet": {"enabled": "yes"}}));
    assert!(cx.debug_bounds("w9-tele-quiet").is_none() && cx.debug_bounds("w9-tele-brief-2").is_none());
}

#[gpui::test]
fn the_rail_chip_follows_an_event_from_a_linked_worktree_folder(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let model = vm.clone();
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(model, services, window, cx));
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let rail = rail_of(&root, cx);
    let key = key_of(&rail, cx, |k| matches!(k, RowKind::Worktree { branch: Some(_), .. }));
    let (repo, branch) = board::worktree_key(&key).map(|(r, b)| (r.to_owned(), b.to_owned())).unwrap();
    let linked = "/elsewhere/linked-tree";
    let list = [GitWorktree { path: repo.clone(), branch: Some("main-line".into()), bare: false, detached: false }, GitWorktree { path: linked.into(), branch: Some(branch.clone()), bare: false, detached: false }];
    vm.update(cx, |m, _| assert!(m.worktrees.table.merge(WorktreeTable::entries_from(&list))));
    assert!(cx.debug_bounds("w8-rail-ci").is_none());
    cx.update(|_, cx| publish("ccm:gh-event", done(linked, &branch, SHA, "success"), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("w8-rail-ci").is_some());
}

#[gpui::test]
fn a_status_reply_older_than_the_latest_request_is_dropped(cx: &mut TestAppContext) {
    let hub = Script::new();
    install(cx, hub);
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| {
        v.set_branch(Some(BRANCH.into()), cx);
        let old = v.begin_ci();
        let new = v.begin_ci();
        v.settle_ci(new, Ok(json!({ "ok": true, "state": "success", "sha": SHA, "runs": [] })), cx);
        v.settle_ci(old, Ok(json!({ "ok": true, "state": "pending", "sha": SHA, "runs": [] })), cx);
        assert_eq!(v.ci().map(|c| c.state), Some(CiState::Success));
    });
}
