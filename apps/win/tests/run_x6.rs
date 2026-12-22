use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::devices::DevicesView;
use orrery_win::features::run::{ApkCompareSheet, BuildCheckSheet, ImportSheet, RunTool, RunUiEvent, RunView};
use orrery_win::ui::kit::{SheetModel, SheetState, SheetView, Step};
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, FakeChannels, Reply};
use orrery_win::vm::devices::AvdMode;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, hub: Arc<dyn Channels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(hub));
    });
}

type Answer = dyn Fn(&str, &[Value]) -> Reply + Send + Sync;

struct Script {
    answer: Box<Answer>,
    calls: Mutex<Vec<(String, Vec<Value>)>>,
}

impl Script {
    fn new(answer: impl Fn(&str, &[Value]) -> Reply + Send + Sync + 'static) -> Arc<Script> {
        Arc::new(Script { answer: Box::new(answer), calls: Mutex::new(Vec::new()) })
    }

    fn of(&self, channel: &str) -> Vec<Vec<Value>> {
        self.calls.lock().iter().filter(|(c, _)| c == channel).map(|(_, a)| a.clone()).collect()
    }

    fn channels(&self) -> Vec<String> {
        self.calls.lock().iter().map(|(c, _)| c.clone()).collect()
    }
}

impl Channels for Script {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        self.calls.lock().push((channel.to_owned(), args.to_vec()));
        (self.answer)(channel, args)
    }
}

fn cfg(id: &str, name: &str) -> Value {
    json!({ "id": id, "name": name, "type": "flutter", "cwd": "/p", "entrypoint": "lib/main.dart", "mode": "debug", "args": "--dart-define=API=topsecret", "env": { "K": "hidden-value" } })
}

fn importer() -> Arc<Script> {
    Script::new(|channel, args| match channel {
        "ccm:run-configs" => Ok(json!([cfg("imp-1", "main"), cfg("mine", "dev")])),
        "ccm:run-config-import" if args[1] == json!("scan") => Ok(json!([cfg("imp-1", "main"), cfg("imp-2", "dev"), cfg("imp-3", "qa")])),
        "ccm:run-config-import" => Ok(json!([cfg("imp-3", "qa")])),
        other => Err(ChannelError::NotPorted(other.to_owned())),
    })
}

#[gpui::test]
fn import_lists_first_masks_secrets_and_sends_only_the_picked_ids_once(cx: &mut TestAppContext) {
    let hub = importer();
    globals(cx, hub.clone());
    let sheet = cx.new(|cx| SheetView::new(ImportSheet::new("/p".into()), cx));
    cx.run_until_parked();
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!(rows.iter().map(|r| (r.id.as_str(), r.selectable)).collect::<Vec<_>>(), [("imp-1", false), ("imp-2", true), ("imp-3", true)]);
    assert!(rows.iter().all(|r| !format!("{r:?}").contains("topsecret") && !format!("{r:?}").contains("hidden-value")));
    assert_ne!(rows[1].status, rows[2].status);
    assert_eq!(hub.of("ccm:run-config-import"), vec![vec![json!("/p"), json!("scan")]]);
    sheet.update(cx, |s, cx| s.trigger("import", None, None, cx));
    cx.run_until_parked();
    assert_eq!(hub.of("ccm:run-config-import").len(), 1);
    sheet.update(cx, |s, cx| {
        s.toggle("imp-3", cx);
        s.trigger("import", None, None, cx);
        s.trigger("import", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(hub.of("ccm:run-config-import")[1], vec![json!("/p"), json!(["imp-3"])]);
    assert_eq!(hub.of("ccm:run-config-import").iter().filter(|a| a[1].is_array()).count(), 1);
    assert!(hub.channels().iter().all(|c| c == "ccm:run-configs" || c == "ccm:run-config-import"));
    sheet.read_with(cx, |s, _| assert!(s.note().is_some()));
}

#[gpui::test]
fn import_load_failure_is_an_error_state(cx: &mut TestAppContext) {
    let hub = Arc::new(FakeChannels::default().failing("ccm:run-configs", ChannelError::Offline));
    globals(cx, hub.clone());
    let sheet = cx.new(|cx| SheetView::new(ImportSheet::new("/p".into()), cx));
    cx.run_until_parked();
    sheet.read_with(cx, |s, _| assert!(matches!(s.state(), SheetState::Failed(_))));
    assert_eq!(hub.called("ccm:run-config-import"), 0);
}

fn checked(path: &str) -> Value {
    json!({ "ok": true, "blocked": true, "skipped": false, "entry": { "id": "e1", "name": path, "status": "fail", "fileSize": 2048, "checks": [
        { "id": "cert", "source": "signature", "status": "fail", "reason": "mismatch", "params": { "sha": "AA", "prev": "BB" } },
        { "id": "testAds", "source": "strings", "status": "ok", "reason": "none", "params": {} } ] } })
}

fn checker() -> Arc<Script> {
    Script::new(|channel, args| match channel {
        "ccm:build-check" => Ok(checked(args[0]["path"].as_str().unwrap_or(""))),
        "ccm:build-pick" => Ok(json!("/p/new.apk")),
        "ccm:build-skip" => Ok(json!({ "ok": true, "skipped": true, "id": "e1" })),
        "ccm:build-history" => Ok(json!({ "ok": true, "machine": "mac:x", "entries": [{ "id": "e1", "name": "a.apk", "status": "ok" }, { "id": "e2", "name": "b.apk", "status": "warn" }] })),
        "ccm:build-compare" => Ok(json!({ "ok": false, "error": "machine" })),
        other => Err(ChannelError::NotPorted(other.to_owned())),
    })
}

#[gpui::test(iterations = 8)]
fn a_late_check_of_the_previous_file_is_dropped(cx: &mut TestAppContext) {
    let hub = checker();
    globals(cx, hub.clone());
    let sheet = cx.new(|cx| SheetView::new(BuildCheckSheet::new("/p".into(), Some("/p/old.apk".into())), cx));
    sheet.update(cx, |s, cx| s.trigger("pick", None, None, cx));
    cx.run_until_parked();
    sheet.read_with(cx, |s, cx| assert_eq!(s.model().rows(cx)[0].title, "/p/new.apk"));
}

#[gpui::test]
fn skipping_a_blocked_build_needs_one_confirm_and_cancel_sends_nothing(cx: &mut TestAppContext) {
    let hub = checker();
    globals(cx, hub.clone());
    let (sheet, vcx) = cx.add_window_view(|_, cx| SheetView::new(BuildCheckSheet::new("/p".into(), Some("/p/a.apk".into())), cx));
    vcx.run_until_parked();
    assert_eq!(hub.of("ccm:build-check"), vec![vec![json!({ "root": "/p", "path": "/p/a.apk", "cached": true })]]);
    let rows = sheet.read_with(vcx, |s, cx| s.model().rows(cx));
    assert!(rows[0].actions.iter().any(|a| a.id == "skip"));
    assert!(rows[1].detail.as_deref().is_some_and(|d| d.contains("AA") && d.contains("BB")));
    for answer in ["Cancel", "Skip this build"] {
        sheet.update_in(vcx, |s, window, cx| s.trigger("skip", Some("file"), Some(window), cx));
        vcx.run_until_parked();
        assert!(vcx.has_pending_prompt());
        let label = if answer == "Cancel" { 1 } else { 0 };
        let title = sheet.update(vcx, |_, cx| {
            let ok = orrery_win::ui::i18n::base_args(cx, "buildCheck.skip", &[]);
            let cancel = orrery_win::ui::i18n::t(cx, "set.cancel");
            [ok, cancel][label].to_string()
        });
        vcx.simulate_prompt_answer(&title);
        vcx.run_until_parked();
        assert_eq!(hub.of("ccm:build-skip").len(), usize::from(answer != "Cancel"), "{answer}");
    }
    assert_eq!(hub.of("ccm:build-skip"), vec![vec![json!({ "root": "/p", "id": "e1" })]]);
    sheet.read_with(vcx, |s, _| assert!(!s.model().can_skip()));
}

#[gpui::test]
fn history_compares_exactly_two_and_shows_the_core_error(cx: &mut TestAppContext) {
    let hub = checker();
    globals(cx, hub.clone());
    let sheet = cx.new(|cx| SheetView::new(BuildCheckSheet::new("/p".into(), None), cx));
    cx.run_until_parked();
    assert!(hub.channels().is_empty());
    sheet.update(cx, |s, cx| s.set_tab("history", cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.toggle("e1", cx);
        s.trigger("compare", None, None, cx);
    });
    cx.run_until_parked();
    assert!(hub.of("ccm:build-compare").is_empty());
    sheet.update(cx, |s, cx| {
        s.toggle("e2", cx);
        s.trigger("compare", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(hub.of("ccm:build-compare"), vec![vec![json!({ "root": "/p", "a": "e1", "b": "e2" })]]);
    sheet.read_with(cx, |s, cx| assert_eq!((s.model().tab, s.model().error.as_deref(), s.model().rows(cx).len()), ("compare", Some("machine"), 0)));
}

fn report(perms: &[&str], manifest: bool) -> Value {
    let m = if manifest { json!({ "pkg": "a.b", "minSdk": "24", "targetSdk": "35", "debuggable": false, "permissions": perms }) } else { Value::Null };
    json!({ "name": "x.apk", "manifest": m, "dexMethods": null })
}

fn apk_hub(manifest: bool) -> Arc<Script> {
    Script::new(move |channel, args| match channel {
        "ccm:apk-pick" => Ok(json!("/p/old.apk")),
        "ccm:apk-compare" if args[0]["path"] == json!("/p/broken.apk") || args[0]["other"] == json!("/p/broken.apk") => Ok(json!({ "ok": false, "error": "not-zip" })),
        "ccm:apk-compare" => {
            let other_is_old = args[0]["other"] == json!("/p/old.apk");
            let other = if other_is_old { report(&["A", "B"], manifest) } else { report(&["B", "C"], manifest) };
            Ok(json!({ "ok": true, "other": other, "diff": { "before": { "fileSize": 100, "versionName": "1" }, "after": { "fileSize": 300, "versionName": "2" }, "groups": [], "added": [], "removed": [], "changed": [], "addedCount": 0, "removedCount": 0, "changedCount": 0 } }))
        }
        other => Err(ChannelError::NotPorted(other.to_owned())),
    })
}

#[gpui::test]
fn apk_compare_runs_once_both_files_exist_and_diffs_permissions(cx: &mut TestAppContext) {
    let hub = apk_hub(true);
    globals(cx, hub.clone());
    let sheet = cx.new(|cx| SheetView::new(ApkCompareSheet::new(Some("/p/new.apk".into())), cx));
    cx.run_until_parked();
    assert!(hub.of("ccm:apk-compare").is_empty());
    sheet.update(cx, |s, cx| s.trigger("older", None, None, cx));
    cx.run_until_parked();
    assert_eq!(hub.of("ccm:apk-compare"), vec![vec![json!({ "path": "/p/new.apk", "other": "/p/old.apk" })], vec![json!({ "path": "/p/old.apk", "other": "/p/new.apk" })]]);
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    let of = |id: &str| rows.iter().find(|r| r.id == id).and_then(|r| r.detail.clone());
    assert_eq!((of("permAdded").as_deref(), of("permRemoved").as_deref()), (Some("C"), Some("A")));
    assert!(of("dex").is_none() && of("fileSize").is_some());
}

#[gpui::test]
fn apk_compare_says_the_manifest_is_missing_and_reports_broken_files(cx: &mut TestAppContext) {
    let hub = apk_hub(false);
    globals(cx, hub.clone());
    let sheet = cx.new(|cx| SheetView::new(ApkCompareSheet::new(Some("/p/new.apk".into())), cx));
    sheet.update(cx, |s, cx| s.trigger("older", None, None, cx));
    cx.run_until_parked();
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert!(rows.iter().any(|r| r.id == "manifest") && rows.iter().all(|r| r.id != "permAdded"));
    let broken = cx.new(|cx| SheetView::new(ApkCompareSheet::new(Some("/p/broken.apk".into())), cx));
    broken.update(cx, |s, cx| s.trigger("older", None, None, cx));
    cx.run_until_parked();
    let rows = broken.read_with(cx, |s, cx| s.model().rows(cx));
    assert!(rows.iter().any(|r| r.id == "error") && rows.iter().all(|r| r.id != "fileSize"));
}

#[gpui::test]
fn picking_nothing_keeps_the_sheet_and_sends_no_compare(cx: &mut TestAppContext) {
    let hub = Arc::new(FakeChannels::default().with("ccm:apk-pick", Value::Null).with("ccm:build-pick", Value::Null));
    globals(cx, hub.clone());
    let mut apk = ApkCompareSheet::new(None);
    let mut build = BuildCheckSheet::new("/p".into(), None);
    cx.update(|cx| {
        assert_eq!(apk.replied("older", &Ok(Value::Null), cx), Step::Nothing);
        assert_eq!(apk.act("swap", None, &[], "", cx), Step::Nothing);
        assert_eq!(build.replied("pick", &Ok(Value::Null), cx), Step::Nothing);
    });
}

#[gpui::test]
fn an_emulator_start_in_flight_is_not_sent_again(cx: &mut TestAppContext) {
    let hub = Arc::new(FakeChannels::default().with("ccm:avd-start", json!({ "ok": true })));
    globals(cx, hub.clone());
    let view = cx.new(DevicesView::new);
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.start_avd("P", AvdMode::Normal, cx);
        v.start_avd("P", AvdMode::Normal, cx);
    });
    cx.run_until_parked();
    assert_eq!(hub.called("ccm:avd-start"), 1);
}

#[gpui::test]
fn run_pane_opens_the_new_tools_with_the_built_apk(cx: &mut TestAppContext) {
    let hub = Arc::new(FakeChannels::default());
    globals(cx, hub.clone());
    let view = cx.new(|cx| RunView::new(Some("/p".into()), cx));
    cx.run_until_parked();
    let seen: Arc<Mutex<Vec<RunUiEvent>>> = Arc::default();
    let sink = seen.clone();
    cx.update(|cx| cx.subscribe(&view, move |_, ev: &RunUiEvent, _| sink.lock().push(ev.clone())).detach());
    view.update(cx, |v, cx| {
        v.open_tool(RunTool::Import, cx);
        v.open_tool(RunTool::BuildCheck, cx);
        v.open_tool(RunTool::ApkCompare, cx);
    });
    cx.run_until_parked();
    let got = seen.lock().clone();
    assert_eq!(got[1], RunUiEvent::Tool(RunTool::BuildCheck, "/p".into(), None));
    assert_eq!(got.len(), 3);
    assert_eq!(hub.called("ccm:run-emulators") + hub.called("ccm:run-launch-emulator") + hub.called("ccm:run-start"), 0);
}
