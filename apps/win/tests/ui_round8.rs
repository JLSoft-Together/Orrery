use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::workspace::hub_agent;
use orrery_win::features::workspace::layout::LocalLaunch;
use orrery_win::term::{PaneHost, PaneHosts, PaneOpen, RemotePty, TermFeed};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::launch::{LaunchAgent, LaunchRequest, REVIEW_COMMAND};
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Default)]
struct FakeHost {
    opened: Mutex<Vec<PaneOpen>>,
}

struct NullPty;

impl RemotePty for NullPty {
    fn input(&self, _: &[u8]) -> bool {
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

impl PaneHost for FakeHost {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, what: &PaneOpen, _: u16, _: u16, _: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        self.opened.lock().push(what.clone());
        Ok(Box::new(NullPty))
    }
}

fn setup(cx: &mut TestAppContext, host: Option<Arc<FakeHost>>) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        if let Some(h) = host {
            cx.set_global(PaneHosts(h));
        }
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

#[test]
fn only_agent_launches_map_to_hub_agents() {
    let mut req = LaunchRequest::local(Some("/r".into()), LaunchAgent::Codex);
    req.model = Some("gpt-5".into());
    assert_eq!(hub_agent(&LocalLaunch::from_request(&req)), Some(PaneOpen::Agent { preset: "codex".into(), cwd: Some("/r".into()), model: Some("gpt-5".into()), permission: None, effort: None, resume: None }));
    req.agent = LaunchAgent::Claude;
    req.model = Some("default".into());
    assert_eq!(hub_agent(&LocalLaunch::from_request(&req)), Some(PaneOpen::Agent { preset: "claude".into(), cwd: Some("/r".into()), model: None, permission: None, effort: None, resume: None }));
    assert_eq!(hub_agent(&LocalLaunch::review("/r".into())), None);
    assert_eq!(hub_agent(&LocalLaunch::shell()), None);
    assert!(LocalLaunch::review("/r".into()).command.as_deref() == Some(REVIEW_COMMAND));
}

#[test]
fn template_permission_and_effort_reach_the_hub_open_request() {
    let mut req = LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
    req.options.permission = Some("plan".into());
    req.options.effort = Some("high".into());
    assert_eq!(hub_agent(&LocalLaunch::from_request(&req)), Some(PaneOpen::Agent { preset: "claude".into(), cwd: Some("/r".into()), model: None, permission: Some("plan".into()), effort: Some("high".into()), resume: None }));
    req.agent = LaunchAgent::Codex;
    req.options.permission = Some("read-only".into());
    assert_eq!(hub_agent(&LocalLaunch::from_request(&req)), Some(PaneOpen::Agent { preset: "codex".into(), cwd: Some("/r".into()), model: None, permission: Some("read-only".into()), effort: None, resume: None }));
}

#[test]
fn resume_reaches_the_hub_open_request_for_claude_and_codex_without_launch_flags() {
    let id = "0f8fad5b-d9cb-469f-a165-70867728950e";
    for (agent, preset) in [(LaunchAgent::Claude, "claude"), (LaunchAgent::Codex, "codex")] {
        let mut req = LaunchRequest::local(Some("/r".into()), agent);
        req.resume = Some(id.into());
        let launch = LocalLaunch::from_request(&req);
        assert_eq!(launch.resume.as_deref(), Some(id));
        assert_eq!(hub_agent(&launch), Some(PaneOpen::Agent { preset: preset.into(), cwd: Some("/r".into()), model: None, permission: None, effort: None, resume: Some(id.into()) }));
    }
    let mut bad = LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
    bad.resume = Some("x; rm".into());
    assert_eq!(hub_agent(&LocalLaunch::from_request(&bad)), None);
    assert_eq!(LocalLaunch::from_request(&LaunchRequest::local(None, LaunchAgent::Claude)).resume, None);
}

#[gpui::test]
fn launching_an_agent_opens_it_in_the_core_pty_host(cx: &mut TestAppContext) {
    let host = Arc::new(FakeHost::default());
    let (root, cx) = setup(cx, Some(host.clone()));
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    let mut req = LaunchRequest::local(Some("/tmp".into()), LaunchAgent::Claude);
    req.model = Some("opus".into());
    ws.update_in(cx, |w, window, cx| w.launch(&req, window, cx));
    cx.run_until_parked();
    ws.update_in(cx, |w, window, cx| w.new_shell(window, cx));
    cx.run_until_parked();
    let opened = host.opened.lock().clone();
    assert_eq!(opened[0], PaneOpen::Agent { preset: "claude".into(), cwd: Some("/tmp".into()), model: Some("opus".into()), permission: None, effort: None, resume: None });
    assert!(matches!(opened[1], PaneOpen::Shell(_)));
    assert_eq!(opened.len(), 2);
}

#[gpui::test]
fn clash_chip_counts_shared_edits_and_opens_only_on_click(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx, None);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| w.open_session("t-rail", window, cx));
    cx.run_until_parked();
    ws.read_with(cx, |w, cx| {
        assert_eq!(w.clash_count("t-rail", cx), 1);
        assert_eq!(w.clash_count("t-log", cx), 0);
        assert!(w.clash_open().is_none());
    });
    ws.update(cx, |w, cx| w.open_clash("t-rail", gpui::point(gpui::px(400.0), gpui::px(60.0)), cx));
    cx.run_until_parked();
    ws.read_with(cx, |w, _| assert_eq!(w.clash_open(), Some("t-rail")));
    ws.update(cx, |w, cx| w.close_clash(cx));
    ws.read_with(cx, |w, _| assert!(w.clash_open().is_none()));
}

#[gpui::test]
fn overview_filter_takes_ime_text(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx, None);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.open_session("t-rail", window, cx);
        w.open_session("t-log", window, cx);
        w.open_overview(false, window, cx);
    });
    cx.run_until_parked();
    cx.simulate_input("lốg");
    cx.run_until_parked();
    ws.read_with(cx, |w, _| assert_eq!(w.overview_query(), Some("lốg")));
    cx.simulate_keystrokes("escape");
    ws.read_with(cx, |w, _| {
        assert_eq!(w.overview_query(), Some(""));
        assert!(w.overview().is_some());
    });
    cx.simulate_keystrokes("escape");
    ws.read_with(cx, |w, _| assert!(w.overview().is_none()));
}
