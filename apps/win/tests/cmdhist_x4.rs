use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::features::cmdhist::{CmdHistView, ID};
use orrery_win::term::cmd_gate::{Facts, gate_insert, gate_run, insertion, runnable};
use orrery_win::term::{Block, PaneHost, PaneHosts, PaneOpen, RemotePty, TermFeed, TermSession, TerminalView};
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, FakeChannels, Load, Reply};
use orrery_win::vm::cmd_history::{self as history, ADD, LIST, REMOVE, Recorder, Tombs};
use orrery_win::vm::dto::Terminal;
use parking_lot::Mutex;
use rail_orca4_support::stage;
use serde_json::{Value, json};
use std::sync::Arc;
use term_core::history::CmdEntry;

#[derive(Default)]
struct Wire {
    typed: Mutex<Vec<u8>>,
    feeds: Mutex<Vec<TermFeed>>,
}

impl Wire {
    fn typed(&self) -> String {
        String::from_utf8_lossy(&self.typed.lock()).into_owned()
    }
}

struct Pty(Arc<Wire>);

impl RemotePty for Pty {
    fn input(&self, data: &[u8]) -> bool {
        self.0.typed.lock().extend_from_slice(data);
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

struct Host(Arc<Wire>);

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        self.0.feeds.lock().push(feed);
        Ok(Box::new(Pty(self.0.clone())))
    }
}

struct Hub(Arc<FakeChannels>);

impl Channels for Hub {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        self.0.call(channel, args)
    }
}

const PROMPT: &[u8] = b"\x1b]633;A\x07$ \x1b]633;B\x07";

fn stored() -> Value {
    json!([
        {"cmd": "cargo test --locked", "code": 101, "ms": 12, "at": 2000},
        {"cmd": "git status", "code": 0, "ms": 3, "at": 1000}
    ])
}

fn term(bytes: &[u8], wire: &Arc<Wire>, cx: &mut VisualTestContext) -> Entity<TerminalView> {
    let feed = TermFeed::new(80, 24, async_channel::bounded(1).0);
    feed.data(bytes);
    let session = TermSession::remote(&feed, Box::new(Pty(wire.clone())));
    cx.update(|_, cx| cx.new(|cx| TerminalView::with_model(session, false, cx)))
}

fn setup(cx: &mut TestAppContext, fake: FakeChannels) -> (Entity<Root>, Arc<FakeChannels>, &mut VisualTestContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let fake = Arc::new(fake);
    let hub = fake.clone();
    cx.update(|_, cx| cx.set_global(ChannelHub(Arc::new(Hub(hub)))));
    (root, fake, cx)
}

fn view(root: &Entity<Root>, term: Option<Entity<TerminalView>>, shell: bool, cwd: Option<&str>, cx: &mut VisualTestContext) -> Entity<CmdHistView> {
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    let cwd = cwd.map(str::to_owned);
    let v = cx.update(|_, cx| cx.new(|cx| CmdHistView::new(vm, term, shell, cwd, cx)));
    cx.run_until_parked();
    v
}

const W: &str = if cfg!(windows) { "C:\\w" } else { "/w" };

fn entry(cmd: &str, at: u64) -> CmdEntry {
    CmdEntry { cmd: cmd.into(), code: 0, ms: 1, at }
}

#[test]
fn the_guard_blocks_everything_that_is_not_an_idle_shell() {
    let ok = Facts { shell: true, live: true, normal_buffer: true, running: false, integrated: true, at_prompt: true };
    assert_eq!(gate_insert(&ok), Ok(()));
    assert_eq!(gate_run(&ok), Ok(()));
    for (facts, why) in [
        (Facts { shell: false, ..ok }, Block::NotShell),
        (Facts { live: false, ..ok }, Block::Unavailable),
        (Facts { normal_buffer: false, ..ok }, Block::Busy),
        (Facts { running: true, ..ok }, Block::Busy),
        (Facts { at_prompt: false, ..ok }, Block::Busy),
    ] {
        assert_eq!(gate_insert(&facts), Err(why), "{facts:?}");
        assert_eq!(gate_run(&facts), Err(why), "{facts:?}");
    }
    let bare = Facts { integrated: false, at_prompt: false, ..ok };
    assert_eq!(gate_insert(&bare), Ok(()));
    assert_eq!(gate_run(&bare), Err(Block::NoIntegration));
}

#[test]
fn multiline_and_control_characters_never_execute() {
    assert_eq!(insertion("a\r\nb\n", false), ("a".into(), true));
    assert_eq!(insertion("a\r\nb\n", true), ("a\nb".into(), false));
    assert_eq!(insertion("ls\n", false), ("ls".into(), false));
    assert_eq!(insertion("ls\x1b[201~\x03", true).0, "ls[201~");
    assert_eq!(runnable("a\nb"), Err(Block::Multiline));
    assert_eq!(runnable("   "), Err(Block::Empty));
    assert_eq!(runnable("ls\n"), Ok("ls".into()));
}

#[gpui::test]
fn prompt_marks_and_the_alt_screen_drive_the_facts(cx: &mut TestAppContext) {
    let (_root, _fake, cx) = setup(cx, FakeChannels::default());
    let wire = Arc::new(Wire::default());
    let facts = |bytes: &[u8], cx: &mut VisualTestContext| {
        let t = term(bytes, &wire, cx);
        t.read_with(cx, |t, _| t.command_facts(true))
    };
    let at_prompt = facts(PROMPT, cx);
    assert!(at_prompt.integrated && at_prompt.at_prompt && at_prompt.normal_buffer);
    let running = facts(&[PROMPT, b"\x1b]633;C\x07"].concat(), cx);
    assert!(running.integrated && !running.at_prompt);
    assert!(!facts(&[PROMPT, b"\x1b[?1049h"].concat(), cx).normal_buffer);
    assert!(!facts(b"plain $ ", cx).integrated);
}

#[test]
fn replayed_and_removed_commands_are_not_written_again() {
    let fake = FakeChannels::default().with(LIST, stored()).with(ADD, json!(true));
    let rec = Recorder::new(Tombs::new());
    rec.record(&fake, "/w", &[entry("git status", 1000), entry("ls", 3000)]);
    rec.record(&fake, "/w", &[entry("ls", 3000)]);
    assert_eq!(fake.called(ADD), 1);
    assert_eq!(fake.calls().last().unwrap().1[1]["cmd"], "ls");
    let tombs = rec.forget("/w", 3000);
    let again = FakeChannels::default().with(LIST, stored()).with(ADD, json!(true));
    Recorder::new(tombs).record(&again, "/w", &[entry("ls", 3000)]);
    assert_eq!(again.called(ADD), 0);
    let down = FakeChannels::default().failing(LIST, ChannelError::Offline).with(ADD, json!(true));
    let rec = Recorder::new(Tombs::new());
    rec.record(&down, "/w", &[entry("ls", 1)]);
    assert_eq!(down.called(ADD), 0);
}

#[test]
fn listing_masks_secrets_and_filters_by_every_token() {
    let items = history::parse(&json!([{"cmd": "export API_KEY=sk-live-123456789 && run", "at": 1}, {"cmd": "git push origin", "at": 2}, {"at": 3}]));
    assert_eq!(items.len(), 2);
    assert!(!items[0].cmd.contains("sk-live-123456789"));
    assert_eq!(history::filter(&items, "PUSH git"), vec![1]);
    assert!(history::filter(&items, "git nope").is_empty());
    assert_eq!(history::step(0, -1, 2), 1);
    assert_eq!(history::project_of(Some("relative")), None);
}

#[test]
fn an_agent_under_the_shell_pid_is_detected() {
    let t: Terminal = serde_json::from_value(json!({"id": "s", "title": "t", "status": "idle", "provider": "claude", "processId": 77, "parentProcessId": 42})).unwrap();
    let list = [t];
    assert!(history::agent_inside(&list, Some(42)));
    assert!(!history::agent_inside(&list, Some(43)));
    assert!(!history::agent_inside(&list, None));
}

#[gpui::test]
fn insert_types_without_enter_and_run_adds_it(cx: &mut TestAppContext) {
    let (root, _fake, cx) = setup(cx, FakeChannels::default().with(LIST, stored()));
    let wire = Arc::new(Wire::default());
    let t = term(PROMPT, &wire, cx);
    let v = view(&root, Some(t), true, Some(W), cx);
    v.update(cx, |v, cx| v.insert(0, cx));
    assert_eq!(wire.typed(), "cargo test --locked");
    wire.typed.lock().clear();
    v.update(cx, |v, cx| v.run(1, cx));
    assert_eq!(wire.typed(), "git status\r");
}

#[gpui::test]
fn blocked_actions_type_nothing_and_say_why(cx: &mut TestAppContext) {
    let (root, _fake, cx) = setup(cx, FakeChannels::default().with(LIST, stored()));
    let wire = Arc::new(Wire::default());
    let bare = term(b"$ ", &wire, cx);
    let v = view(&root, Some(bare), true, Some(W), cx);
    v.update(cx, |v, cx| v.run(0, cx));
    assert_eq!(v.read_with(cx, |v, _| v.note()), Some("x4.block.noIntegration"));
    let agent = term(PROMPT, &wire, cx);
    let v = view(&root, Some(agent.clone()), false, Some(W), cx);
    v.update(cx, |v, cx| v.insert(0, cx));
    v.update(cx, |v, cx| v.run(0, cx));
    assert_eq!(v.read_with(cx, |v, _| v.note()), Some("x4.block.notShell"));
    agent.read_with(cx, |t, _| t.session().unwrap().marks().lock().pid = Some(42));
    let inside: Terminal = serde_json::from_value(json!({"id": "s", "title": "t", "status": "idle", "provider": "codex", "parentProcessId": 42})).unwrap();
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    vm.update(cx, |m, _| m.state.terminals.push(inside));
    let v = view(&root, Some(agent), true, Some(W), cx);
    v.update(cx, |v, cx| v.insert(0, cx));
    assert_eq!(v.read_with(cx, |v, _| v.note()), Some("x4.block.notShell"));
    assert_eq!(wire.typed(), "");
}

#[gpui::test]
fn states_cover_no_project_empty_failure_and_retry(cx: &mut TestAppContext) {
    let (root, fake, cx) = setup(cx, FakeChannels::default().failing(LIST, ChannelError::Offline));
    let v = view(&root, None, false, None, cx);
    assert_eq!(v.read_with(cx, |v, _| v.project().map(str::to_owned)), None);
    assert_eq!(fake.called(LIST), 0);
    let v = view(&root, None, false, Some(W), cx);
    assert!(v.read_with(cx, |v, _| matches!(v.items(), Load::Failed(_))));
    fake.set(LIST, json!([]));
    v.update(cx, |v, cx| v.load(cx));
    assert!(v.read_with(cx, |v, _| v.items().is_loading()));
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.items().ready().is_some_and(Vec::is_empty)));
}

#[gpui::test]
fn removing_takes_two_steps_and_a_failure_brings_the_row_back(cx: &mut TestAppContext) {
    let (root, fake, cx) = setup(cx, FakeChannels::default().with(LIST, stored()).with(REMOVE, json!(true)));
    let v = view(&root, None, false, Some(W), cx);
    v.update(cx, |v, cx| v.request_remove(0, cx));
    cx.run_until_parked();
    assert_eq!(fake.called(REMOVE), 0);
    assert!(v.read_with(cx, |v, _| v.armed().is_some()));
    v.update(cx, |v, cx| v.request_remove(0, cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().iter().find(|c| c.0 == REMOVE).unwrap().1[1], json!({"cmd": "cargo test --locked", "at": 2000}));
    assert_eq!(v.read_with(cx, |v, _| v.shown().len()), 1);
    fake.set(REMOVE, json!(false));
    v.update(cx, |v, cx| v.request_remove(0, cx));
    v.update(cx, |v, cx| v.request_remove(0, cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |v, _| (v.shown().len(), v.note())), (1, Some("x4.hist.removeFailed")));
}

#[gpui::test]
fn ctrl_shift_h_opens_filters_and_escapes(cx: &mut TestAppContext) {
    let (root, _fake, cx) = setup(cx, FakeChannels::default().with(LIST, stored()));
    let wire = Arc::new(Wire::default());
    let host = wire.clone();
    cx.update(|_, cx| cx.set_global(PaneHosts(Arc::new(Host(host)))));
    root.update_in(cx, |r, window, cx| r.workspace().clone().update(cx, |w, cx| w.new_shell_in(W, window, cx)));
    cx.run_until_parked();
    wire.feeds.lock()[0].data(PROMPT);
    cx.simulate_keystrokes("ctrl-shift-h");
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some(ID));
    assert!(cx.debug_bounds("cmdhist.row.1").is_some());
    cx.simulate_input("git");
    cx.run_until_parked();
    assert!(cx.debug_bounds("cmdhist.row.1").is_none());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(wire.typed(), "git status");
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
    cx.simulate_keystrokes("ctrl-shift-h");
    cx.run_until_parked();
    wire.typed.lock().clear();
    cx.simulate_keystrokes("down shift-enter");
    cx.run_until_parked();
    assert_eq!(wire.typed(), "git status\r");
    cx.simulate_keystrokes("ctrl-shift-h");
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
}

#[gpui::test]
fn finished_commands_of_a_shell_tab_are_recorded_once(cx: &mut TestAppContext) {
    let (root, fake, cx) = setup(cx, FakeChannels::default().with(LIST, json!([])).with(ADD, json!(true)));
    let wire = Arc::new(Wire::default());
    let host = wire.clone();
    cx.update(|_, cx| cx.set_global(PaneHosts(Arc::new(Host(host)))));
    root.update_in(cx, |r, window, cx| r.workspace().clone().update(cx, |w, cx| w.new_shell_in(W, window, cx)));
    cx.run_until_parked();
    let feed = wire.feeds.lock()[0].clone();
    for _ in 0..2 {
        feed.marks().lock().queue_history([entry("npm test", 5000)]);
        feed.wake();
        cx.run_until_parked();
    }
    assert_eq!(fake.called(ADD), 1);
    assert_eq!(fake.calls().iter().find(|c| c.0 == ADD).unwrap().1[0], json!(W));
}

#[gpui::test]
fn cli_chip_needs_old_data_and_update_only_types(cx: &mut TestAppContext) {
    let (root, fake, cx) = setup(cx, FakeChannels::default().with("ccm:cli-versions", json!({"claude": null, "codex": null})));
    let wire = Arc::new(Wire::default());
    let host = wire.clone();
    cx.update(|_, cx| cx.set_global(PaneHosts(Arc::new(Host(host)))));
    let feed = root.read_with(cx, |r, _| r.cli_feed().clone());
    feed.update(cx, |f, cx| f.load(true, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("status-bar.cli").is_none());
    assert_eq!(fake.called("ccm:cli-versions"), 1);
    root.update(cx, |r, cx| r.start_cli_poll(cx));
    cx.executor().advance_clock(std::time::Duration::from_secs(60));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:cli-versions"), 1);
    fake.set("ccm:cli-versions", json!({"claude": "0.0.1"}));
    feed.update(cx, |f, cx| f.load(true, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("status-bar.cli").is_some());
    root.update_in(cx, |r, window, cx| r.open_cli(window, cx));
    cx.run_until_parked();
    let at = cx.debug_bounds("cli.update.0").expect("update button").center();
    cx.simulate_click(at, gpui::Modifiers::none());
    cx.run_until_parked();
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!(wire.typed(), "claude update");
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
}

#[gpui::test]
fn outline_and_usages_keys_explain_when_no_file_is_open(cx: &mut TestAppContext) {
    let (root, _fake, cx) = setup(cx, FakeChannels::default());
    let text = |cx: &mut VisualTestContext| root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.input.text.clone()).collect::<Vec<_>>());
    for id in ["wsOutline", "wsUsages"] {
        root.update_in(cx, |r, window, cx| r.run_cmd(id, window, cx));
        cx.run_until_parked();
        assert_eq!(text(cx).len(), 1, "{id}");
    }
}
