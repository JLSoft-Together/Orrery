use std::sync::Arc;
use std::time::Duration;

use super::*;

const ID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

fn abs_dir() -> &'static str {
    if cfg!(windows) { "C:/x" } else { "/x" }
}

#[test]
fn open_links_need_a_preset_and_an_absolute_local_folder() {
    assert_eq!(parse("agent-monitor://open?cwd=D:%5Cwork", true), Some(Link::Open { preset: "claude".into(), cwd: "D:\\work".into(), resume: None }));
    assert_eq!(parse("agent-monitor://open?agent=shell&cwd=/Users/a", false), Some(Link::Open { preset: "shell".into(), cwd: "/Users/a".into(), resume: None }));
    assert_eq!(
        parse(&format!("agent-monitor://open?agent=codex&cwd=C:/x&resume={ID}"), true),
        Some(Link::Open { preset: "codex".into(), cwd: "C:/x".into(), resume: Some(ID.into()) })
    );
    for bad in [
        "agent-monitor://open?cwd=relative",
        "agent-monitor://open?cwd=%5C%5Cserver%5Cshare",
        "agent-monitor://open?agent=rm&cwd=C:%5Cx",
        "agent-monitor://open?cwd=C:%5Cx%0A",
        "agent-monitor://open?agent=shell&cwd=C:%5Cx&resume=0f8fad5b-d9cb-469f-a165-70867728950e",
        "agent-monitor://open?cwd=C:%5Cx&resume=nope",
        "agent-monitor://open",
        "other://open?cwd=C:%5Cx",
        "agent-monitor://nope?cwd=C:%5Cx",
    ] {
        assert_eq!(parse(bad, true), None, "{bad}");
    }
    assert_eq!(parse("agent-monitor://open?cwd=/Users/a", true), None);
}

#[test]
fn toast_links_carry_their_key() {
    assert_eq!(parse("agent-monitor://focus?k=abc&t=t1", true), Some(Link::Focus { key: "abc".into(), terminal: Some("t1".into()) }));
    assert_eq!(parse("agent-monitor://focus?t=t1", true), None);
    assert_eq!(parse("agent-monitor://snooze?k=a&t=b&m=5", true), Some(Link::Snooze { query: "k=a&t=b&m=5".into() }));
    let menu = "agent-monitor://menu?k=a&p=p1&s=s1&i=1";
    assert_eq!(parse(menu, true), Some(Link::Menu { raw: menu.into() }));
}

#[test]
fn links_wait_in_order_until_the_page_is_ready() {
    let mut q = Queue::default();
    assert_eq!(q.offer("a"), None);
    assert_eq!(q.offer("b"), None);
    assert_eq!(q.ready(), vec!["a", "b"]);
    assert_eq!(q.offer("c"), Some("c"));
    assert!(q.ready().is_empty());
}

#[test]
fn a_reload_holds_links_until_it_finishes() {
    let mut q = Queue::default();
    q.ready();
    q.started();
    assert_eq!(q.offer("a"), None);
    assert_eq!(q.ready(), vec!["a"]);
    assert_eq!(q.offer("b"), Some("b"));
}

#[test]
fn the_queue_keeps_only_the_newest_links() {
    let mut q = Queue::default();
    for i in 0..QUEUE_MAX + 3 {
        assert_eq!(q.offer(i), None);
    }
    let drained = q.ready();
    assert_eq!(drained.len(), QUEUE_MAX);
    assert_eq!(drained.first(), Some(&3));
    assert_eq!(drained.last(), Some(&(QUEUE_MAX + 2)));
}

#[test]
fn the_link_is_found_among_the_second_instance_args() {
    let args = vec!["C:\\orrery.exe".to_owned(), "agent-monitor://open?cwd=C:%5Cx".to_owned()];
    assert_eq!(link_in(&args).as_deref(), Some("agent-monitor://open?cwd=C:%5Cx"));
    assert_eq!(link_in(&["x".to_owned()]), None);
}

fn wait_until(done: impl Fn() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !done() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_deep_link_waits_while_the_workspace_is_not_ready() {
    use crate::core::ShellKind;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    use std::sync::atomic::Ordering;
    let (core, dir) = temp_core("links-ready");
    let ui = Arc::new(FakeUi::new().with_main(true));
    let workspace = Arc::new(FakeWorkspace::new());
    workspace.focus_ok.store(true, Ordering::SeqCst);
    core.attach(ui.clone(), ShellKind::Page(workspace.clone()));
    page_ready(&core);
    handle(&core, "agent-monitor://focus?k=abc&t=t1");
    assert_eq!(core.links.waiting(), 1);
    std::thread::sleep(Duration::from_millis(50));
    assert!(lock(&workspace.focused).is_empty());
    workspace.ready.store(true, Ordering::SeqCst);
    page_ready(&core);
    assert_eq!(core.links.waiting(), 0);
    wait_until(|| ui.shown.load(Ordering::SeqCst) > 0);
    assert_eq!(*lock(&workspace.focused), vec!["t1".to_owned()]);
    assert_eq!(ui.shown.load(Ordering::SeqCst), 1);
    handle(&core, "agent-monitor://focus?k=abc");
    wait_until(|| ui.shown.load(Ordering::SeqCst) > 1);
    assert_eq!(ui.shown.load(Ordering::SeqCst), 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_reloading_page_holds_links_even_when_the_workspace_is_ready() {
    use crate::core::ShellKind;
    use crate::testing::{temp_core, FakeUi, FakeWorkspace};
    let (core, dir) = temp_core("links-reload");
    core.attach(Arc::new(FakeUi::new().with_main(true)), ShellKind::Page(Arc::new(FakeWorkspace::new().online())));
    handle(&core, "agent-monitor://focus?k=abc&t=t1");
    assert_eq!(core.links.waiting(), 1);
    page_ready(&core);
    page_started(&core);
    handle(&core, &format!("agent-monitor://open?cwd={}", abs_dir()));
    assert_eq!(core.links.waiting(), 1);
    handle(&core, "agent-monitor://menu?k=a&p=p&s=s");
    handle(&core, "agent-monitor://nope");
    assert_eq!(core.links.waiting(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_open_link_asks_the_workspace_and_warns_on_failure() {
    use crate::core::ShellKind;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    let (core, dir) = temp_core("links-open");
    std::fs::create_dir_all(&dir).unwrap();
    let ui = Arc::new(FakeUi::new().with_main(true));
    let workspace = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionOpen, json!({ "ok": false, "error": "live" })));
    core.attach(ui.clone(), ShellKind::Page(workspace.clone()));
    page_ready(&core);
    let cwd = dir.to_string_lossy().into_owned();
    let raw = format!("agent-monitor://open?agent=shell&cwd={}", url::form_urlencoded::byte_serialize(cwd.as_bytes()).collect::<String>());
    handle(&core, &raw);
    wait_until(|| !lock(&ui.confirms).is_empty());
    let calls = workspace.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, WorkspaceAction::SessionOpen);
    assert_eq!(calls[0].caller, Caller::Url);
    assert_eq!(calls[0].args["preset"], "shell");
    assert_eq!(lock(&ui.confirms)[0].title, core.t().link_live);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_burst_of_open_links_runs_in_order_and_a_warning_does_not_hold_the_next() {
    use crate::core::ShellKind;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    let (core, dir) = temp_core("links-burst");
    std::fs::create_dir_all(&dir).unwrap();
    let ui = Arc::new(FakeUi::new().with_main(true));
    let workspace = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionOpen, json!({ "ok": false, "error": "live" })));
    core.attach(ui.clone(), ShellKind::Page(workspace.clone()));
    page_ready(&core);
    let folders: Vec<String> = (0..8)
        .map(|i| {
            let f = dir.join(format!("p{i}"));
            std::fs::create_dir_all(&f).unwrap();
            f.to_string_lossy().into_owned()
        })
        .collect();
    for f in &folders {
        handle(&core, &format!("agent-monitor://open?agent=shell&cwd={}", url::form_urlencoded::byte_serialize(f.as_bytes()).collect::<String>()));
    }
    wait_until(|| workspace.calls().len() == folders.len() && lock(&ui.confirms).len() == folders.len());
    let got: Vec<String> = workspace.calls().iter().map(|c| c.args["cwd"].as_str().unwrap().rsplit(['/', '\\']).next().unwrap().to_owned()).collect();
    assert_eq!(got, (0..8).map(|i| format!("p{i}")).collect::<Vec<_>>());
    assert_eq!(lock(&ui.confirms).len(), folders.len());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn session_urls_follow_the_win_handler_rules() {
    for ok in ["orrery://session/local/abc-1", "orrery://session/local/abc/", "orrery://session/my%20box/a%2Fb%3Fc"] {
        assert!(is_session_url(ok), "{ok}");
    }
    let long = format!("orrery://session/m/{}", "x".repeat(600));
    for bad in [
        "orrery://session/",
        "orrery://session/local",
        "orrery://session/local/",
        "orrery://session//id",
        "orrery://session/a/b/c",
        "orrery://session/a/b?x=1",
        "orrery://other/a/b",
        "agent-monitor://session/a/b",
        "orrery://session/a/b\n",
        "orrery://session/a/%0A",
        "orrery://session/a/%zz",
        "orrery://session/a/%4",
        long.as_str(),
    ] {
        assert!(!is_session_url(bad), "{bad}");
    }
}

fn native_rig(tag: &str) -> (Arc<HostCore>, Arc<crate::testing::FakeUi>, Arc<crate::testing::FakeEffects>, std::path::PathBuf) {
    let (core, dir) = crate::testing::temp_core(tag);
    let ui = Arc::new(crate::testing::FakeUi::new().with_main(true));
    let fx = Arc::new(crate::testing::FakeEffects::new());
    core.attach(ui.clone(), crate::core::ShellKind::Native(fx.clone()));
    (core, ui, fx, dir)
}

#[test]
fn a_native_focus_link_without_a_terminal_raises_the_window_and_is_never_queued() {
    use std::sync::atomic::Ordering;
    let (core, ui, fx, dir) = native_rig("links-native-window");
    assert!(core.workspace().ready());
    handle(&core, "agent-monitor://focus?k=abc");
    assert_eq!(core.links.waiting(), 0);
    wait_until(|| fx.focused.load(Ordering::SeqCst) == 1);
    assert!(ui.shown.load(Ordering::SeqCst) >= 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_native_focus_link_for_an_unknown_terminal_falls_back_to_selecting_it() {
    use crate::testing::lock;
    let (core, ui, fx, dir) = native_rig("links-native-select");
    assert!(native_pane_of(&core, "t-missing").is_none());
    handle(&core, "agent-monitor://focus?k=abc&t=t-missing");
    wait_until(|| ui.emitted().iter().any(|(_, e, v)| e == "ccm:select" && v == "t-missing"));
    assert!(lock(&fx.reveals).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_native_open_link_still_waits_for_the_workspace() {
    let (core, _ui, _fx, dir) = native_rig("links-native-open");
    handle(&core, &format!("agent-monitor://open?agent=shell&cwd={}", abs_dir()));
    assert_eq!(core.links.waiting(), 1);
    let _ = std::fs::remove_dir_all(dir);
}
