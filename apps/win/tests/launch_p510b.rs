use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::launch::NewSessionView;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::launch::LaunchAgent;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use core_vm::workspace::templates::LaunchTemplate;
use orrery_win::term::{PaneHost, PaneHosts, PaneOpen, RemotePty, TermFeed};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::launch_prefs::touch;
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, Arc<DevPaneInput>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let input = Arc::new(DevPaneInput::default());
    let services = Services::with_input(input.clone());
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, input, vcx)
}

fn tpl() -> LaunchTemplate {
    LaunchTemplate { id: "t1".into(), name: "Plan".into(), agent: "claude".into(), model: Some("opus".into()), permission_mode: Some("plan".into()), effort: None, prompt: Some("line one\nline two".into()) }
}

fn launcher(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> gpui::Entity<NewSessionView> {
    root.read_with(cx, |r, _| r.launcher().cloned().expect("launcher"))
}

#[gpui::test]
fn template_chip_creates_a_pane_with_flags_and_remembers_the_project_choice(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.launch_templates = vec![tpl()]));
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    view.update(cx, |v, cx| {
        v.set_agent(LaunchAgent::Claude, cx);
    });
    view.update(cx, |v, cx| {
        assert_eq!(v.model().templates_here().len(), 1);
        v.set_agent(LaunchAgent::Claude, cx);
    });
    let id = view.read_with(cx, |v, _| v.model().templates_here()[0].id.clone());
    view.update(cx, |v, cx| v.toggle_template(&id, cx));
    let req = view.read_with(cx, |v, _| v.model().request().expect("request"));
    assert_eq!(req.command().as_deref(), Some("claude --model opus --permission-mode plan"));
    assert_eq!(req.prefill.as_deref(), Some("line one\nline two"));
    view.update(cx, |v, cx| v.create(cx));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.launcher().is_none()));
    cx.update(|_, cx| {
        let p = prefs_store::get(cx);
        assert!(!p.project_mru.is_empty());
        assert_eq!(p.project_defaults.0.len(), 1);
        assert_eq!(p.project_defaults.0[0].1.template.as_deref(), Some("t1"));
        assert_eq!(p.last_agent, Some(LaunchAgent::Claude));
    });
}

#[gpui::test]
fn new_template_is_saved_through_the_form_and_deleted_again(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    view.update_in(cx, |v, window, cx| v.open_form(None, window, cx));
    cx.simulate_input("Review");
    view.read_with(cx, |v, _| assert_eq!(v.form().expect("form").draft().name, "Review"));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert!(v.form().is_none());
        assert_eq!(v.model().templates_here().len(), 1);
        assert!(v.model().selected_template().is_some());
    });
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).launch_templates.len(), 1));
    view.update_in(cx, |v, window, cx| {
        let id = v.model().selected_template().map(|t| t.id.clone());
        v.open_form(id.as_deref(), window, cx);
    });
    view.update(cx, |v, cx| v.delete_template(cx));
    cx.update(|_, cx| assert!(prefs_store::get(cx).launch_templates.is_empty()));
    view.read_with(cx, |v, _| assert!(v.model().selected_template().is_none()));
}

#[gpui::test]
fn empty_name_keeps_the_form_open_with_an_error_and_escape_goes_back_to_the_launcher(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    view.update_in(cx, |v, window, cx| v.open_form(None, window, cx));
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |v, _| assert!(v.form().expect("still open").error().is_some()));
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |v, _| assert!(v.form().is_none()));
    assert!(root.read_with(cx, |r, _| r.launcher().is_some()));
    cx.simulate_keystrokes("escape");
    assert!(root.read_with(cx, |r, _| r.launcher().is_none()));
}

struct Pty(Arc<Mutex<Vec<u8>>>);

impl RemotePty for Pty {
    fn input(&self, data: &[u8]) -> bool {
        self.0.lock().expect("bytes").extend_from_slice(data);
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

#[derive(Default)]
struct Host {
    feeds: Mutex<Vec<TermFeed>>,
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        self.feeds.lock().expect("feeds").push(feed);
        Ok(Box::new(Pty(self.bytes.clone())))
    }
}

fn launch_template(cx: &mut TestAppContext, host: Arc<Host>) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| cx.set_global(PaneHosts(host)));
    let (root, _, vcx) = setup(cx);
    vcx.update(|_, cx| prefs_store::update(cx, |p| p.launch_templates = vec![tpl()]));
    root.update_in(vcx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, vcx);
    view.update(vcx, |v, cx| v.toggle_template("t1", cx));
    view.update(vcx, |v, cx| v.create(cx));
    vcx.run_until_parked();
    (root, vcx)
}

#[gpui::test]
fn prefill_waits_for_bracketed_paste_and_never_leaks_a_return(cx: &mut TestAppContext) {
    let host = Arc::new(Host::default());
    let (_root, cx) = launch_template(cx, host.clone());
    assert!(host.bytes.lock().expect("bytes").is_empty());
    host.feeds.lock().expect("feeds")[0].data(b"\x1b[?2004h");
    cx.executor().advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    let got = String::from_utf8(host.bytes.lock().expect("bytes").clone()).expect("utf8");
    assert_eq!(got, "\x1b[200~line one\rline two\x1b[201~");
    assert!(!got.ends_with('\r'));
}

#[gpui::test]
fn prefill_gives_up_after_the_deadline_with_a_toast_and_sends_nothing(cx: &mut TestAppContext) {
    let host = Arc::new(Host::default());
    let (root, cx) = launch_template(cx, host.clone());
    assert!(root.read_with(cx, |r, _| r.toasts().is_empty()));
    cx.executor().advance_clock(Duration::from_secs(9));
    cx.run_until_parked();
    assert!(host.bytes.lock().expect("bytes").is_empty());
    assert_eq!(root.read_with(cx, |r, _| r.toasts().len()), 1);
}

fn accounts_fake(pick: &str) -> Arc<FakeChannels> {
    Arc::new(FakeChannels::default().with("ccm:accounts-list", json!({ "claude": { "pick": pick, "list": [{ "id": "c1", "email": "a@x", "loggedIn": true }, { "id": "c2", "email": "b@x", "loggedIn": true }] } })))
}

fn pick_account_and_create(fake: Arc<FakeChannels>, cx: &mut TestAppContext) -> (gpui::Entity<Root>, usize, &mut VisualTestContext) {
    cx.update(|cx| cx.set_global(ChannelHub(fake)));
    let (root, _, vcx) = setup(cx);
    root.update_in(vcx, |r, window, cx| r.open_launcher(window, cx));
    vcx.run_until_parked();
    let view = launcher(&root, vcx);
    let before = root.read_with(vcx, |r, cx| r.workspace().read(cx).layout().tab_ids().count());
    view.update(vcx, |v, cx| v.set_account("c2", cx));
    view.update(vcx, |v, cx| v.create(cx));
    vcx.run_until_parked();
    (root, before, vcx)
}

#[gpui::test]
fn failed_account_switch_stops_the_launch_with_a_toast(cx: &mut TestAppContext) {
    let fake = accounts_fake("c1");
    fake.set("ccm:accounts-pick", json!({ "ok": false }));
    let (root, before, cx) = pick_account_and_create(fake.clone(), cx);
    assert_eq!(fake.called("ccm:accounts-pick"), 1);
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).layout().tab_ids().count()), before);
    assert_eq!(root.read_with(cx, |r, _| r.toasts().len()), 1);
}

#[gpui::test]
fn account_switch_picks_then_opens_the_pane(cx: &mut TestAppContext) {
    let fake = accounts_fake("c1");
    fake.set("ccm:accounts-pick", json!({ "ok": true }));
    let (root, before, cx) = pick_account_and_create(fake.clone(), cx);
    assert_eq!(fake.called("ccm:accounts-pick"), 1);
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).layout().tab_ids().count()), before + 1);
}

#[gpui::test]
fn account_already_current_at_launch_time_is_not_switched_again(cx: &mut TestAppContext) {
    let fake = accounts_fake("c1");
    cx.update(|cx| cx.set_global(ChannelHub(fake.clone())));
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    cx.run_until_parked();
    let view = launcher(&root, cx);
    view.update(cx, |v, cx| v.set_account("c2", cx));
    fake.set("ccm:accounts-list", json!({ "claude": { "pick": "c2", "list": [] } }));
    view.update(cx, |v, cx| v.create(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:accounts-pick"), 0);
    assert_eq!(root.read_with(cx, |r, _| r.toasts().len()), 0);
}

#[gpui::test]
fn worktree_launch_touches_the_main_project_in_the_mru(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let view = launcher(&root, cx);
    let (project, req) = view.read_with(cx, |v, _| {
        let mut r = v.model().request().expect("request");
        let p = r.project.clone().expect("project");
        r.cwd = Some(format!("{p}-wt/x"));
        (p, r)
    });
    assert_eq!(req.project.as_deref(), Some(project.as_str()));
    view.update(cx, |v, cx| v.create(cx));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).project_mru[0].path, project));
}

#[gpui::test]
fn project_switcher_skips_the_current_project_and_follows_recent_use(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.update(|_, cx| {
        prefs_store::update(cx, |p| {
            p.project_mru = orrery_win::vm::launch_prefs::touch(&p.project_mru, "local", "/Users/dev/work/orrery", 10);
        })
    });
    root.update_in(cx, |r, window, cx| r.open_project_switcher(false, window, cx));
    let view = root.read_with(cx, |r, _| r.dialog().cloned().expect("dialog").downcast::<orrery_win::features::launch::ProjectSwitcherView>().expect("switcher"));
    let all: Vec<String> = view.read_with(cx, |v, _| v.model().filtered().iter().map(|e| e.path.clone()).collect());
    assert_eq!(all, ["/Users/dev/work/orrery"]);
    let other = "/Users/dev/work/gone".to_owned();
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| prefs_store::update(cx, |p| p.project_mru = touch(&touch(&[], "local", "/Users/dev/work/orrery", 10), "local", &other, 20)));
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| w.open_session("t-rail", window, cx));
    cx.run_until_parked();
    root.update_in(cx, |r, window, cx| r.open_project_switcher(false, window, cx));
    let view = root.read_with(cx, |r, _| r.dialog().cloned().expect("dialog").downcast::<orrery_win::features::launch::ProjectSwitcherView>().expect("switcher"));
    view.read_with(cx, |v, _| {
        assert_eq!(v.model().filtered()[0].path, "/Users/dev/work/orrery");
        assert_eq!(v.model().current().map(|e| e.path.clone()).as_deref(), Some("/Users/dev/work/orrery"));
    });
}

#[gpui::test]
fn drop_fill_keeps_all_lines_and_never_submits(cx: &mut TestAppContext) {
    let (root, input, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| w.open_session("t-rail", window, cx));
    cx.run_until_parked();
    assert!(root.update_in(cx, |r, window, cx| r.choose_agent("a.png\r\nb.png \r\n".into(), window, cx)));
    cx.run_until_parked();
    let sent = input.sent();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].ends_with("+a.png\nb.png "), "{sent:?}");
    assert!(!root.update_in(cx, |r, window, cx| r.choose_agent("\n\n".into(), window, cx)));
}
