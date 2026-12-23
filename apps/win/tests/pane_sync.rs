use core_vm::workspace::{UiLayout, WsPane};
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::workspace::WorkspaceView;
use orrery_win::features::workspace::layout::TabKind;
use orrery_win::features::workspace::pane_sync::{PaneLink, launch_of};
use orrery_win::term::PaneHosts;
use orrery_win::term::remote::{PaneHost, PaneIdent, PaneOpen};
use orrery_win::term::session::{RemotePty, TermFeed};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::launch::LaunchAgent;
use orrery_win::vm::model::VmModel;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::json;
use std::sync::Arc;

const PHONE: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

struct Pty(Arc<Mutex<u32>>);

impl RemotePty for Pty {
    fn input(&self, _: &[u8]) -> bool {
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {
        *self.0.lock() += 1;
    }
}

#[derive(Default)]
struct Host {
    opened: Mutex<Vec<(PaneIdent, PaneOpen)>>,
    closed: Arc<Mutex<u32>>,
}

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, _: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        Err("a linked pane must open with its key".into())
    }
    fn open_as(&self, ident: &PaneIdent, what: &PaneOpen, _: u16, _: u16, _: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        self.opened.lock().push((ident.clone(), what.clone()));
        Ok(Box::new(Pty(self.closed.clone())))
    }
}

#[derive(Default)]
struct Core {
    keys: Mutex<u32>,
    seen: Mutex<Vec<UiLayout>>,
    extra: Mutex<Vec<WsPane>>,
    closed: Mutex<Vec<String>>,
    named: Mutex<Option<String>>,
}

impl PaneLink for Core {
    fn sync(&self, ui: &UiLayout) -> Option<Vec<WsPane>> {
        self.seen.lock().push(ui.clone());
        let extra = self.extra.lock().clone();
        let closed = self.closed.lock().clone();
        let own = ui.panes.iter().filter(|p| !extra.iter().any(|x| x.key == p.key)).map(|p| WsPane { key: p.key.clone(), preset: p.preset.clone(), cwd: p.cwd.clone(), parked: !p.started, tab_name: self.named.lock().clone(), ..WsPane::default() });
        Some(own.chain(extra.iter().cloned()).filter(|p| !closed.contains(&p.key)).collect())
    }
    fn new_key(&self) -> String {
        let mut n = self.keys.lock();
        *n += 1;
        format!("k{n}")
    }
}

fn world(cx: &mut TestAppContext) -> (Arc<Core>, Arc<Host>, Entity<WorkspaceView>, &mut VisualTestContext) {
    let (core, host) = (Arc::new(Core::default()), Arc::new(Host::default()));
    let hosts: Arc<dyn PaneHost> = host.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(PaneHosts(hosts)));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    let (ws, cx) = cx.add_window_view(|_, cx| WorkspaceView::new(vm, cx));
    let link: Arc<dyn PaneLink> = core.clone();
    ws.update_in(cx, |w, window, cx| w.link_panes(link, window, cx));
    cx.run_until_parked();
    (core, host, ws, cx)
}

fn poke(ws: &Entity<WorkspaceView>, cx: &mut VisualTestContext) {
    ws.read_with(cx, |w, _| w.poke_panes());
    cx.run_until_parked();
}

fn from_phone() -> WsPane {
    WsPane { key: PHONE.into(), preset: "claude".into(), cwd: Some("/r".into()), session: Some("s-1".into()), tab: "t1".into(), ..WsPane::default() }
}

#[gpui::test]
fn a_shell_opened_here_is_sent_with_the_key_its_terminal_uses(cx: &mut TestAppContext) {
    let (core, host, ws, cx) = world(cx);
    assert_eq!(core.seen.lock().as_slice(), [UiLayout::default()]);
    ws.update_in(cx, |w, window, cx| w.new_shell_in("/r", window, cx));
    cx.run_until_parked();
    let last = core.seen.lock().last().cloned().expect("sync");
    assert_eq!(last.active.as_deref(), Some("k1"));
    assert_eq!((last.panes[0].key.as_str(), last.panes[0].preset.as_str(), last.panes[0].started), ("k1", "shell", true));
    assert_eq!(host.opened.lock()[0], (PaneIdent { key: "k1".into(), ..PaneIdent::default() }, PaneOpen::Shell(Some("/r".into()))));
}

#[gpui::test]
fn a_pane_from_the_phone_opens_behind_starts_at_once_and_closes_with_it(cx: &mut TestAppContext) {
    let (core, host, ws, cx) = world(cx);
    ws.update_in(cx, |w, window, cx| w.new_shell_in("/r", window, cx));
    cx.run_until_parked();
    let first = ws.read_with(cx, |w, _| w.layout().active_tab().map(|t| t.id));
    core.extra.lock().push(from_phone());
    poke(&ws, cx);
    ws.read_with(cx, |w, _| {
        assert_eq!(w.shell_count(), 2);
        assert_eq!(w.layout().active_tab().map(|t| t.id), first, "the tab in use keeps the focus");
    });
    let (ident, what) = host.opened.lock().last().cloned().expect("opened");
    assert_eq!((ident.key.as_str(), ident.session.as_deref()), (PHONE, Some("s-1")));
    assert!(matches!(what, PaneOpen::Agent { preset, .. } if preset == "claude"));
    assert_eq!(core.seen.lock().last().expect("sync").panes.len(), 2);
    ws.update_in(cx, |w, window, cx| w.focus_pane(PHONE, window, cx));
    assert_ne!(ws.read_with(cx, |w, _| w.layout().active_tab().map(|t| t.id)), first);
    core.closed.lock().push(PHONE.into());
    poke(&ws, cx);
    assert_eq!(ws.read_with(cx, |w, _| (w.shell_count(), w.closed_count())), (1, 1));
    assert_eq!(*host.closed.lock(), 1);
}

#[gpui::test]
fn focusing_a_pane_that_has_not_arrived_yet_waits_for_it(cx: &mut TestAppContext) {
    let (core, _, ws, cx) = world(cx);
    ws.update_in(cx, |w, window, cx| w.new_shell_in("/r", window, cx));
    cx.run_until_parked();
    core.extra.lock().push(from_phone());
    ws.update_in(cx, |w, window, cx| w.focus_pane(PHONE, window, cx));
    cx.run_until_parked();
    ws.read_with(cx, |w, _| {
        let id = w.layout().active_tab().map(|t| t.id).expect("active");
        assert_eq!(w.pane_key(id), Some(PHONE));
        assert!(w.may_hold_pane(PHONE) && !w.may_hold_pane("t-log"));
    });
}

#[gpui::test]
fn a_name_given_on_the_phone_shows_on_the_tab(cx: &mut TestAppContext) {
    let (core, _, ws, cx) = world(cx);
    ws.update_in(cx, |w, window, cx| w.new_shell_in("/r", window, cx));
    *core.named.lock() = Some("Main".into());
    poke(&ws, cx);
    ws.read_with(cx, |w, _| assert!(matches!(&w.layout().active_tab().expect("tab").kind, TabKind::Local(l) if l.name.as_deref() == Some("Main"))));
}

#[test]
fn a_core_pane_keeps_its_launch_options_and_resume_id() {
    let mut p = from_phone();
    p.launch = Some(json!({ "model": "opus", "effort": "high" }));
    let l = launch_of(&p);
    assert_eq!((l.agent, l.model.as_deref(), l.effort.as_deref(), l.cwd.as_deref()), (LaunchAgent::Claude, Some("opus"), Some("high"), Some("/r")));
    p.resume = Some(PHONE.into());
    assert_eq!(launch_of(&p).resume.as_deref(), Some(PHONE));
    p.preset = "shell".into();
    p.resume = None;
    assert_eq!(launch_of(&p).agent, LaunchAgent::Shell);
}

#[gpui::test]
fn a_pane_moved_on_the_phone_goes_next_to_the_pane_it_joined(cx: &mut TestAppContext) {
    let (core, _, ws, cx) = world(cx);
    for dir in ["/a", "/b", "/c"] {
        ws.update_in(cx, |w, window, cx| w.new_shell_in(dir, window, cx));
        cx.run_until_parked();
    }
    let keys = |ws: &Entity<WorkspaceView>, cx: &mut VisualTestContext| ws.read_with(cx, |w, _| w.layout().tab_ids().filter_map(|id| w.pane_key(id).map(str::to_owned)).collect::<Vec<_>>());
    let pane = |key: &str, tab: &str| WsPane { key: key.into(), preset: "shell".into(), tab: tab.into(), ..WsPane::default() };
    *core.extra.lock() = vec![pane("k1", "t1"), pane("k2", "t2"), pane("k3", "t3")];
    poke(&ws, cx);
    assert_eq!(keys(&ws, cx), ["k1", "k2", "k3"]);
    ws.update_in(cx, |w, window, cx| w.focus_pane("k2", window, cx));
    *core.extra.lock() = vec![pane("k1", "t1"), pane("k3", "t1"), pane("k2", "t2")];
    poke(&ws, cx);
    assert_eq!(keys(&ws, cx), ["k1", "k3", "k2"]);
    assert_eq!(ws.read_with(cx, |w, _| w.layout().active_tab().and_then(|t| w.pane_key(t.id).map(str::to_owned))).as_deref(), Some("k2"));
}

#[gpui::test]
fn a_name_from_the_phone_is_saved_with_the_layout(cx: &mut TestAppContext) {
    let (core, _, ws, cx) = world(cx);
    ws.update_in(cx, |w, window, cx| w.new_shell_in("/r", window, cx));
    *core.named.lock() = Some("Main".into());
    poke(&ws, cx);
    let saved = ws.read_with(cx, |w, _| w.save_layout("last"));
    let json = serde_json::to_value(&saved).expect("json");
    assert_eq!(json["groups"][0]["tabs"][0], json!({ "kind": "shell", "cwd": "/r", "name": "Main" }));
    let (other, _, next, cx) = world(cx);
    next.update_in(cx, |w, window, cx| w.restore_layout(&saved, window, cx));
    cx.run_until_parked();
    assert!(other.seen.lock().iter().any(|l| l.panes.iter().any(|p| p.name.as_deref() == Some("Main"))));
}
