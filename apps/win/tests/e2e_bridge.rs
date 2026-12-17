#![cfg(feature = "e2e")]

use e2e_proto::{Cmd, ErrorCode};
use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, prelude::*};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::e2e::exec::{Ctx, run_sync};
use orrery_win::e2e::probe;
use orrery_win::os::tray_menu::{IconState, IconTheme, MenuItemModel, TrayIcon, TrayView};
use orrery_win::ui::kit::{Button, CheckState, TextInput, Toggle, ToggleKind, ToggleModel};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_peers;
use orrery_win::vm::model::VmModel;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;

struct Harness {
    hits: Rc<Cell<u32>>,
    input: gpui::Entity<TextInput>,
    toggle: Rc<Cell<bool>>,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        orrery_win::e2e::registry::begin_frame(window, cx);
        let hits = self.hits.clone();
        let on = self.toggle.get();
        let flag = self.toggle.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(Button::new("go", "Go").on_click(move |_, _| hits.set(hits.get() + 1)))
            .child(Button::new("locked", "Locked").disabled(true))
            .child(Toggle::new("dark", ToggleModel::new(ToggleKind::Switch, if on { CheckState::On } else { CheckState::Off })).on_change(move |st, _, _| flag.set(st == CheckState::On)))
            .child(self.input.clone())
    }
}

fn globals(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
}

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        let a = window.draw(cx);
        a.clear(cx);
    });
}

fn harness(cx: &mut TestAppContext) -> (Ctx, Rc<Cell<u32>>, Rc<Cell<bool>>, VisualTestContext) {
    globals(cx);
    let hits = Rc::new(Cell::new(0));
    let toggle = Rc::new(Cell::new(false));
    let (h2, t2) = (hits.clone(), toggle.clone());
    let handle = cx.add_window(move |window, cx| {
        let input = cx.new(|cx| TextInput::new("Name".into(), None, cx).named("name"));
        let _ = window;
        Harness { hits: h2, input, toggle: t2 }
    });
    let mut vcx = VisualTestContext::from_window(handle.into(), cx);
    draw(&mut vcx);
    (ctx_for(handle.into()), hits, toggle, vcx)
}

fn ctx_for(handle: gpui::AnyWindowHandle) -> Ctx {
    Ctx { handle, out_dir: std::env::temp_dir().join(format!("orrery-e2e-test-out-{}", std::process::id())), allow_agent_input: false }
}

fn root(cx: &mut TestAppContext) -> (Ctx, VisualTestContext) {
    globals(cx);
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    vm.update(cx, |m, cx| {
        let now = jiff::Timestamp::now();
        m.set_machines(fixture_peers::peers(now), fixture_peers::local_questions(), cx);
    });
    let handle = cx.add_window(|window, cx| Root::new(vm, orrery_win::vm::services::Services::dev(true, true), window, cx));
    let mut vcx = VisualTestContext::from_window(handle.into(), cx);
    draw(&mut vcx);
    (ctx_for(handle.into()), vcx)
}

fn call(cx: &mut TestAppContext, ctx: &Ctx, cmd: Cmd) -> Result<Value, e2e_proto::ErrorBody> {
    cx.update(|app| run_sync(cmd, ctx, app))
}

fn find(id: &str) -> Cmd {
    Cmd::Find { id: Some(id.into()), role: None, text: None, within: None, all: false }
}

fn click(id: &str) -> Cmd {
    Cmd::Click { id: Some(id.into()), node: None, button: None, count: None, mods: vec![] }
}

#[gpui::test]
fn tree_find_and_text_see_kit_nodes(cx: &mut TestAppContext) {
    let (ctx, ..) = harness(cx);
    let go = call(cx, &ctx, find("kit.button.go")).unwrap();
    assert_eq!((go["role"].as_str(), go["label"].as_str(), go["enabled"].as_bool(), go["visible"].as_bool()), (Some("button"), Some("Go"), Some(true), Some(true)));
    assert!(go["bounds"]["w"].as_f64().unwrap() > 0.0);
    let all = call(cx, &ctx, Cmd::Find { id: Some("kit.button.*".into()), role: None, text: None, within: None, all: true }).unwrap();
    assert_eq!(all.as_array().unwrap().len(), 2);
    assert_eq!(call(cx, &ctx, Cmd::Find { id: Some("kit.button.*".into()), role: None, text: None, within: None, all: false }).unwrap_err().code, ErrorCode::Ambiguous);
    assert_eq!(call(cx, &ctx, find("kit.button.nope")).unwrap_err().code, ErrorCode::NotFound);
    assert_eq!(call(cx, &ctx, Cmd::Text { id: "kit.button.go".into() }).unwrap(), json!("Go"));
    let by_text = call(cx, &ctx, Cmd::Find { id: None, role: Some("button".into()), text: Some("Lock".into()), within: None, all: false }).unwrap();
    assert_eq!(by_text["id"], "kit.button.locked");
    let tree = call(cx, &ctx, Cmd::Tree { root: None, depth: None, visible: Some(true) }).unwrap();
    assert_eq!(tree["role"], "window");
    assert!(!tree["children"].as_array().unwrap().is_empty());
}

#[gpui::test]
fn click_activates_and_respects_disabled(cx: &mut TestAppContext) {
    let (ctx, hits, toggle, mut vcx) = harness(cx);
    let hit = call(cx, &ctx, click("kit.button.go")).unwrap();
    assert!(hit["hit"]["x"].as_f64().unwrap() > 0.0);
    draw(&mut vcx);
    assert_eq!(hits.get(), 1);
    assert_eq!(call(cx, &ctx, click("kit.button.locked")).unwrap_err().code, ErrorCode::Disabled);
    assert_eq!(hits.get(), 1);
    call(cx, &ctx, click("kit.switch.dark")).unwrap();
    draw(&mut vcx);
    assert!(toggle.get());
    assert_eq!(call(cx, &ctx, find("kit.switch.dark")).unwrap()["value"], "on");
}

#[gpui::test]
fn type_and_key_edit_the_focused_input(cx: &mut TestAppContext) {
    let (ctx, _hits, _t, mut vcx) = harness(cx);
    call(cx, &ctx, Cmd::Type { text: "Đạt x".into(), id: Some("kit.input.name".into()) }).unwrap();
    draw(&mut vcx);
    assert_eq!(call(cx, &ctx, Cmd::Text { id: "kit.input.name".into() }).unwrap(), json!("Đạt x"));
    call(cx, &ctx, Cmd::Key { combo: "Backspace".into(), id: None, os: false }).unwrap();
    draw(&mut vcx);
    assert_eq!(call(cx, &ctx, Cmd::Text { id: "kit.input.name".into() }).unwrap(), json!("Đạt "));
    assert_eq!(call(cx, &ctx, Cmd::Key { combo: "Ctrl".into(), id: None, os: false }).unwrap_err().code, ErrorCode::BadArgs);
    assert_eq!(call(cx, &ctx, Cmd::Key { combo: "a".into(), id: None, os: true }).unwrap_err().code, ErrorCode::Unsupported);
}

#[gpui::test]
fn scroll_window_metrics_and_screenshot(cx: &mut TestAppContext) {
    let (ctx, _h, _t, _vcx) = harness(cx);
    let s = call(cx, &ctx, Cmd::Scroll { id: "kit.button.go".into(), dx: 0.0, dy: 40.0, to: None }).unwrap();
    assert_eq!(s["offset"]["dy"], 40.0);
    assert_eq!(call(cx, &ctx, Cmd::Scroll { id: "kit.button.go".into(), dx: 0.0, dy: 0.0, to: Some("row-1".into()) }).unwrap_err().code, ErrorCode::Unsupported);
    call(cx, &ctx, Cmd::Window { op: "resize".into(), w: Some(900), h: Some(700) }).unwrap();
    assert_eq!(call(cx, &ctx, Cmd::Window { op: "resize".into(), w: None, h: None }).unwrap_err().code, ErrorCode::BadArgs);
    assert_eq!(call(cx, &ctx, Cmd::Window { op: "spin".into(), w: None, h: None }).unwrap_err().code, ErrorCode::BadArgs);
    let m = call(cx, &ctx, Cmd::Metrics { window: Some(500) }).unwrap();
    assert!(m["rssPrivate"].as_u64().unwrap() > 0);
    assert!(m["frames"]["n"].is_u64() && m["cpu"].is_f64());
    let shot = call(cx, &ctx, Cmd::Screenshot { target: "window".into(), id: None, scale: None, name: "e2e-unit".into() });
    match shot {
        Ok(v) => {
            assert!(v["w"].as_u64().unwrap() > 0);
            let _ = std::fs::remove_dir_all(&ctx.out_dir);
        }
        Err(e) => assert_eq!(e.code, ErrorCode::Unsupported),
    }
    assert_eq!(call(cx, &ctx, Cmd::Screenshot { target: "window".into(), id: None, scale: None, name: "../x".into() }).unwrap_err().code, ErrorCode::BadArgs);
}

#[gpui::test]
fn common_commands_vm_menu_status_answer_notify(cx: &mut TestAppContext) {
    let (ctx, _vcx) = root(cx);
    let counts = call(cx, &ctx, Cmd::Vm { slice: "counts".into() }).unwrap();
    assert!(counts["terminals"].as_u64().unwrap() > 0);
    assert_eq!(call(cx, &ctx, Cmd::Vm { slice: "page".into() }).unwrap()["page"], "workspace");
    assert!(call(cx, &ctx, Cmd::Vm { slice: "snapshot".into() }).unwrap()["terminals"].is_array());
    assert!(call(cx, &ctx, Cmd::Vm { slice: "prefs".into() }).unwrap().is_object());
    assert_eq!(call(cx, &ctx, Cmd::Vm { slice: "zzz".into() }).unwrap_err().code, ErrorCode::BadArgs);
    assert_eq!(call(cx, &ctx, Cmd::Menu { path: vec!["File".into()] }).unwrap_err().code, ErrorCode::Unsupported);
    assert_eq!(call(cx, &ctx, Cmd::StatusItem { op: "read".into(), id: None }).unwrap_err().code, ErrorCode::Unsupported);

    probe::tray_applied(&TrayView {
        items: vec![MenuItemModel::Entry { id: "open".into(), label: "Open".into(), enabled: true }, MenuItemModel::Separator, MenuItemModel::Entry { id: "quit".into(), label: "Quit".into(), enabled: true }],
        icon: TrayIcon { state: IconState::Idle, theme: IconTheme::Dark, size: 16 },
        tooltip: "Orrery".into(),
    });
    probe::badge_set(3);
    let read = call(cx, &ctx, Cmd::StatusItem { op: "read".into(), id: None }).unwrap();
    assert_eq!(read["badge"], 3);
    assert!(read["items"].as_array().unwrap().iter().any(|i| i["id"] == "quit"));
    call(cx, &ctx, Cmd::StatusItem { op: "click".into(), id: Some("quit".into()) }).unwrap();
    assert_eq!(orrery_win::boot::single::events().try_recv().ok(), Some(orrery_win::os::OsEvent::QuitRequest));
    assert_eq!(call(cx, &ctx, Cmd::StatusItem { op: "click".into(), id: Some("nope".into()) }).unwrap_err().code, ErrorCode::NotFound);

    let pending = call(cx, &ctx, Cmd::Answer { dialog: "Quit".into(), value: json!("ok") }).unwrap();
    assert_eq!(pending["pending"], 1);
    assert_eq!(probe::answer_confirm("Quit Orrery?", 2, 1), Some(0));
    assert_eq!(call(cx, &ctx, Cmd::Answer { dialog: String::new(), value: json!("ok") }).unwrap_err().code, ErrorCode::BadArgs);

    let sink: std::sync::Arc<dyn orrery_win::vm::notify::Notifier> = std::sync::Arc::new(orrery_win::vm::notify::RecordingNotifier::default());
    let rec = probe::wrap_notifier(sink);
    rec.post(&orrery_win::vm::notify::Notification {
        id: "n1".into(),
        thread: "t".into(),
        title: "Needs you".into(),
        body: "session waits".into(),
        session: orrery_win::vm::machines::SessionRef::new("local", "t1"),
        security: false,
        open_label: "Open".into(),
        actions: vec![],
        reply: None,
    });
    let log = call(cx, &ctx, Cmd::NotifyLog { since: None }).unwrap();
    let last = log.as_array().unwrap().last().unwrap().clone();
    assert_eq!((last["title"].as_str(), last["kind"].as_str(), last["masked"].as_bool()), (Some("Needs you"), Some("notification"), Some(true)));
    let seq = last["seq"].as_u64().unwrap();
    assert!(call(cx, &ctx, Cmd::NotifyLog { since: Some(seq) }).unwrap().as_array().unwrap().is_empty());
}

#[gpui::test]
fn pref_roundtrip_and_unsupported_commands(cx: &mut TestAppContext) {
    let (ctx, _vcx) = root(cx);
    call(cx, &ctx, Cmd::PrefsSet { key: "term_font".into(), value: json!(15) }).unwrap();
    assert_eq!(call(cx, &ctx, Cmd::PrefsGet { key: "term_font".into() }).unwrap(), json!(15));
    assert_eq!(call(cx, &ctx, Cmd::PrefsSet { key: "no_such".into(), value: json!(1) }).unwrap_err().code, ErrorCode::BadArgs);
    assert_eq!(call(cx, &ctx, Cmd::App { op: "lag".into(), at: None, ms: None }).unwrap_err().code, ErrorCode::Unsupported);
    assert_eq!(call(cx, &ctx, Cmd::App { op: "crash".into(), at: Some("ffi".into()), ms: None }).unwrap_err().code, ErrorCode::Unsupported);
    assert_eq!(call(cx, &ctx, Cmd::Seed { fixture: "monitor".into(), args: json!({}) }).unwrap_err().code, ErrorCode::Unsupported);
}

#[gpui::test]
fn typing_without_id_is_refused_in_an_agent_pane(cx: &mut TestAppContext) {
    let (ctx, mut vcx) = root(cx);
    let handle = ctx.handle.downcast::<Root>().unwrap();
    handle
        .update(cx, |root, window, cx| {
            let ws = root.workspace().clone();
            ws.update(cx, |w, cx| w.open_session("t-crop", window, cx));
        })
        .unwrap();
    draw(&mut vcx);
    assert_eq!(call(cx, &ctx, Cmd::Type { text: "x".into(), id: None }).unwrap_err().code, ErrorCode::Forbidden);
    assert_eq!(call(cx, &ctx, Cmd::Key { combo: "a".into(), id: None, os: false }).unwrap_err().code, ErrorCode::Forbidden);
    let allowed = Ctx { allow_agent_input: true, ..ctx.clone() };
    call(cx, &allowed, Cmd::Key { combo: "Escape".into(), id: None, os: false }).unwrap();
}

fn interactive_ids_ok(tree: &Value, allow: &[&str], bad: &mut Vec<String>) {
    const ROLES: [&str; 7] = ["button", "textfield", "checkbox", "switch", "tab", "row", "menuitem"];
    let id = tree["id"].as_str().unwrap_or_default();
    let role = tree["role"].as_str().unwrap_or_default();
    let dotted = id.split('.').count() >= 3 && id.starts_with("kit.") && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'));
    if ROLES.contains(&role) && !dotted && !allow.contains(&id) {
        bad.push(format!("{role} {id}"));
    }
    for c in tree["children"].as_array().into_iter().flatten() {
        interactive_ids_ok(c, allow, bad);
    }
}

#[gpui::test]
fn ids_coverage_interactive_nodes_have_dotted_ids(cx: &mut TestAppContext) {
    let (ctx, ..) = harness(cx);
    let tree = call(cx, &ctx, Cmd::Tree { root: None, depth: None, visible: None }).unwrap();
    let mut bad = Vec::new();
    interactive_ids_ok(&tree, &[], &mut bad);
    assert!(bad.is_empty(), "{bad:?}");
    let (ctx, mut vcx) = root(cx);
    vcx.dispatch_action(orrery_win::app::keymap::Jump);
    draw(&mut vcx);
    let tree = call(cx, &ctx, Cmd::Tree { root: None, depth: None, visible: None }).unwrap();
    interactive_ids_ok(&tree, &[], &mut bad);
    assert!(bad.is_empty(), "{bad:?}");
}
