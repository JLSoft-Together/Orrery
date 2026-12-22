use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::history::{DEBOUNCE, FEED_DEADLINE, HistoryEvent, HistoryView, Inventory, Phase, RecapSheet, Saved, Unused, save_csv};
use orrery_win::ui::kit::{SheetModel, Step};
use orrery_win::vm::channels::{ChannelError, ChannelHub, FakeChannels};
use orrery_win::vm::commands::{CoreCommand, RecordingCommands};
use orrery_win::vm::history_feed::HistoryFeed;
use orrery_win::vm::host_view::HostFeed;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const SID: &str = "11111111-2222-3333-4444-555555555555";

struct Kit<'a> {
    vm: Entity<VmModel>,
    view: Entity<HistoryView>,
    sent: Arc<RecordingCommands>,
    events: Rc<RefCell<Vec<HistoryEvent>>>,
    cx: &'a mut VisualTestContext,
}

fn inventory() -> Value {
    json!({ "configured": [{ "name": "idle", "scopes": ["user"] }], "skills": { "user": ["beta"], "project": [] } })
}

fn open(cx: &mut TestAppContext, fake: FakeChannels) -> Kit<'_> {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(fake)));
    });
    let sent = Arc::new(RecordingCommands::default());
    let commands = sent.clone();
    let vm = cx.new(|_| {
        let mut m = VmModel::empty();
        m.set_commands(commands);
        m
    });
    let events: Rc<RefCell<Vec<HistoryEvent>>> = Rc::default();
    let for_view = vm.clone();
    let (view, vcx) = cx.add_window_view(|_, cx| HistoryView::new(for_view, cx));
    let log = events.clone();
    vcx.update(|_, cx| cx.subscribe(&view, move |_, ev: &HistoryEvent, _| log.borrow_mut().push(ev.clone())).detach());
    vcx.run_until_parked();
    Kit { vm, view, sent, events, cx: vcx }
}

fn ok() -> FakeChannels {
    FakeChannels::default().with("ccm:ext-status", inventory())
}

impl Kit<'_> {
    fn feed(&mut self, history: HistoryFeed) {
        self.vm.update(self.cx, |m, cx| m.apply_batch(vec![SourceMsg::Host(Box::new(HostFeed { history, ..HostFeed::default() }))], cx));
        self.cx.run_until_parked();
    }

    fn starts(&self) -> Vec<(String, String, u32)> {
        self.sent
            .sent()
            .into_iter()
            .filter_map(|c| match c {
                CoreCommand::PromptSearchStart { id, query, days } => Some((id, query, days)),
                _ => None,
            })
            .collect()
    }

    fn type_prompt(&mut self, text: &str) {
        self.view.update(self.cx, |v, cx| v.set_prompt(text, cx));
        self.cx.run_until_parked();
    }

    fn wait(&mut self, d: Duration) {
        self.cx.executor().advance_clock(d);
        self.cx.run_until_parked();
    }
}

fn saved() -> HistoryFeed {
    let at = jiff::Timestamp::now().to_string();
    HistoryFeed {
        sessions: Some(vec![json!({ "id": "old", "title": "Finished work", "cwd": "/w/app", "sessionId": SID, "model": "claude-opus-5", "startedAt": at, "endedAt": at, "inputTokens": 1, "outputTokens": 1, "cacheReadTokens": 0, "subagents": 0 })]),
        timeline: Some(json!({ "day": "2026-12-22", "lanes": [{ "id": "old", "title": "Lane", "segments": [{ "from": "2026-12-22T01:00:00Z", "to": "2026-12-22T02:00:00Z", "status": "working" }] }] })),
        tool_stats: Some(json!({ "days": 30, "project": null, "projects": [], "tools": [{ "name": "Read", "n": 4 }], "skills": [], "agents": [], "mcp": [], "used30": { "skills": [], "mcp": [] } })),
        ..Default::default()
    }
}

#[gpui::test]
fn opening_asks_the_core_and_shows_ended_sessions_timeline_and_unused(cx: &mut TestAppContext) {
    let mut k = open(cx, ok());
    assert_eq!(k.sent.sent(), [CoreCommand::HistoryGet, CoreCommand::TimelineGet, CoreCommand::HeatmapGet, CoreCommand::ToolStatsGet]);
    k.feed(saved());
    k.view.update(k.cx, |v, cx| {
        assert_eq!((v.data().total_sessions, v.data().total_calls), (1, 4));
        assert_eq!(v.timeline().lanes.len(), 1);
        assert!(!v.feed_failed());
        let Unused::Items(items) = v.unused(cx) else { panic!("unused") };
        assert_eq!(items.len(), 2);
        assert_eq!(v.shown()[0].title, "Finished work");
    });
    assert!(k.cx.debug_bounds("page.history.timeline").is_some());
    assert!(k.cx.debug_bounds("page.history.unused").is_some());
    assert!(k.cx.debug_bounds("page.history.prompts").is_some());
}

#[gpui::test]
fn a_silent_core_fails_after_the_deadline_and_retry_asks_again(cx: &mut TestAppContext) {
    let mut k = open(cx, ok());
    k.wait(FEED_DEADLINE);
    k.view.read_with(k.cx, |v, _| assert!(v.feed_failed()));
    let before = k.sent.sent().len();
    k.view.update(k.cx, |v, cx| v.ask_feed(cx));
    k.view.read_with(k.cx, |v, _| assert!(!v.feed_failed()));
    assert_eq!(k.sent.sent().len(), before + 4);
    k.feed(saved());
    k.wait(FEED_DEADLINE);
    k.view.read_with(k.cx, |v, _| assert!(!v.feed_failed()));
}

#[gpui::test]
fn an_inventory_error_is_shown_and_can_be_retried(cx: &mut TestAppContext) {
    let mut k = open(cx, FakeChannels::default().failing("ccm:ext-status", ChannelError::Offline));
    k.feed(saved());
    k.view.update(k.cx, |v, cx| assert_eq!((v.inventory().clone(), v.unused(cx)), (Inventory::Failed, Unused::Failed)));
    k.cx.update(|_, cx| cx.set_global(ChannelHub(Arc::new(FakeChannels::default().with("ccm:ext-status", Value::Null)))));
    k.view.update(k.cx, |v, cx| v.ask_inventory(cx));
    k.cx.run_until_parked();
    k.view.update(k.cx, |v, cx| assert_eq!(v.unused(cx), Unused::NoInventory));
}

#[gpui::test]
fn typing_is_debounced_old_answers_are_dropped_and_nothing_is_sent_to_an_agent(cx: &mut TestAppContext) {
    let mut k = open(cx, ok());
    k.feed(saved());
    k.type_prompt("nee");
    k.wait(DEBOUNCE / 2);
    k.type_prompt("needle");
    k.wait(DEBOUNCE / 2);
    assert!(k.starts().is_empty());
    k.wait(DEBOUNCE);
    let first = k.starts();
    assert_eq!((first.len(), first[0].1.as_str(), first[0].2), (1, "needle", 30));
    k.view.update(k.cx, |v, cx| v.set_days(7, cx));
    k.cx.run_until_parked();
    let second = k.starts()[1].clone();
    assert_eq!(second.2, 7);
    assert!(k.sent.sent().contains(&CoreCommand::PromptSearchCancel { id: first[0].0.clone() }));
    k.feed(HistoryFeed { search: Some(json!({ "searchId": first[0].0, "state": "done", "hits": [{ "sessionId": "stale" }] })), ..Default::default() });
    k.view.read_with(k.cx, |v, _| assert!(v.search().hits.is_empty()));
    let hit = json!({ "sessionId": SID, "cwd": "/w/app", "cwdExists": true, "matches": 1, "lastAt": "2026-12-20T09:00:00Z", "snippets": ["a needle here"] });
    k.feed(HistoryFeed { search: Some(json!({ "searchId": second.0, "state": "done", "filesDone": 3, "filesTotal": 3, "hits": [hit] })), ..Default::default() });
    k.view.read_with(k.cx, |v, _| assert_eq!((v.search().phase, v.search().hits.len()), (Phase::Done, 1)));
    assert!(k.events.borrow().is_empty());
    k.type_prompt("");
    k.view.read_with(k.cx, |v, _| assert_eq!((v.search().phase, v.search().hits.len()), (Phase::Idle, 0)));
}

#[gpui::test]
fn a_search_without_progress_fails_and_is_cancelled(cx: &mut TestAppContext) {
    let mut k = open(cx, ok());
    k.feed(saved());
    k.type_prompt("x");
    k.wait(DEBOUNCE);
    let id = k.starts()[0].0.clone();
    k.wait(Duration::from_secs(11));
    k.view.read_with(k.cx, |v, _| assert_eq!(v.search().phase, Phase::Failed));
    assert!(k.sent.sent().contains(&CoreCommand::PromptSearchCancel { id }));
}

#[gpui::test]
fn csv_is_written_where_the_system_dialog_says(cx: &mut TestAppContext) {
    let k = open(cx, ok());
    let records = saved().sessions.unwrap_or_default();
    let now = jiff::Timestamp::now().as_millisecond();
    let mut sheet = RecapSheet::new(&[], now, 0).with_history(records);
    let payload = k.cx.update(|_, cx| match sheet.act("csv", None, &[], "", cx) {
        Step::Event("recap.csv", payload) => payload,
        other => panic!("{:?}", matches!(other, Step::Nothing)),
    });
    let dir = std::env::temp_dir().join(format!("orrery-x2-csv-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let target = dir.join("out.csv");
    let got: Rc<RefCell<Vec<Saved>>> = Rc::default();
    for pick in [Some(target.clone()), None] {
        let task = k.cx.update(|_, cx| save_csv(&payload, cx));
        k.cx.simulate_new_path_selection(|_| pick);
        let got = got.clone();
        k.cx.executor().allow_parking();
        k.cx.update(|_, cx| cx.spawn(async move |_| { let saved = task.await; got.borrow_mut().push(saved); }) .detach());
        k.cx.run_until_parked();
    }
    assert_eq!(*got.borrow(), [Saved::Done, Saved::Cancelled]);
    let text = std::fs::read_to_string(&target).expect("csv");
    assert!(text.starts_with("\u{feff}title,cwd,branch") && text.contains("Finished work"), "{text}");
    let _ = std::fs::remove_dir_all(dir);
}
