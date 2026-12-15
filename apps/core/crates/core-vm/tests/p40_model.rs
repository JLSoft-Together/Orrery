use core_store::model::ActivityEvent;
use core_vm::derive::away::{AwayTerminal, AwayTracker, BackInput, AWAY_MIN_MS};
use core_vm::derive::inbox::{InboxReason, RemoteInbox};
use core_vm::derive::remote_summary::{build_summary, summary_hash, PaneFacts, RemoteSnapshot, SummaryInput};
use core_vm::derive::resources::{format_bytes, format_cpu, ResourcesView};
use core_vm::share_mode::{ShareMode, StoreWrite};
use core_vm::toasts::{DismissReason, TimerOp, ToastInput, ToastKind, ToastQueue};
use core_vm::workspace::layout::{group, leaf, split, GroupMeta, SplitDir};
use core_vm::workspace::{Pane, PaneKind, PaneState, Tab};
use serde_json::{json, Value};

fn toast(id: &str, ms: Option<u64>) -> ToastInput {
    ToastInput { id: Some(id.into()), kind: ToastKind::Info, text: id.into(), title: None, detail: None, meta: None, art: None, timeout_ms: ms, actions: Vec::new() }
}

fn armed(out: &core_vm::toasts::ToastOut) -> Vec<String> {
    out.ops.iter().filter_map(|o| if let TimerOp::Arm { id, .. } = o { Some(id.clone()) } else { None }).collect()
}

#[test]
fn toasts_show_three_newest_and_arm_only_those() {
    let mut q = ToastQueue::default();
    for id in ["a", "b", "c"] {
        let (_, out) = q.push(toast(id, None));
        assert_eq!(armed(&out), vec![id.to_string()]);
    }
    let (_, out) = q.push(toast("d", None));
    assert_eq!(q.visible().iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["b", "c", "d"]);
    assert!(out.ops.contains(&TimerOp::Clear { id: "a".into() }));
    assert_eq!(armed(&out), vec!["d".to_string()]);
    let out = q.dismiss("d", DismissReason::Close);
    assert_eq!(armed(&out), vec!["a".to_string()]);
    assert_eq!(out.dismissed.map(|(t, r)| (t.id, r)), Some(("d".into(), DismissReason::Close)));
}

#[test]
fn toasts_replace_same_id_keep_position_and_rearm() {
    let mut q = ToastQueue::default();
    q.push(toast("a", Some(1000)));
    q.push(toast("b", None));
    let (_, out) = q.push(ToastInput { text: "new".into(), ..toast("a", Some(1000)) });
    assert_eq!(q.list().iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(q.list()[0].input.text, "new");
    assert_eq!(out.ops, vec![TimerOp::Clear { id: "a".into() }, TimerOp::Arm { id: "a".into(), ms: 1000 }]);
}

#[test]
fn toasts_zero_timeout_never_arms_and_hold_pauses() {
    let mut q = ToastQueue::default();
    let (_, out) = q.push(toast("sticky", Some(0)));
    assert!(out.ops.is_empty());
    let (_, out) = q.push(toast("t", None));
    assert_eq!(out.ops, vec![TimerOp::Arm { id: "t".into(), ms: 6000 }]);
    assert_eq!(q.hold("t", true).ops, vec![TimerOp::Clear { id: "t".into() }]);
    assert_eq!(q.hold("t", false).ops, vec![TimerOp::Arm { id: "t".into(), ms: 6000 }]);
    let out = q.fire("t");
    assert_eq!(out.dismissed.map(|(_, r)| r), Some(DismissReason::Timeout));
    assert!(out.ops.is_empty());
}

#[test]
fn toasts_remove_is_silent_and_dismiss_top_takes_newest() {
    let mut q = ToastQueue::default();
    q.push(toast("a", None));
    q.push(toast("b", None));
    let out = q.remove("a");
    assert!(out.dismissed.is_none());
    assert_eq!(q.list().len(), 1);
    let out = q.dismiss_top(DismissReason::Esc).expect("top");
    assert_eq!(out.dismissed.map(|(t, r)| (t.id, r)), Some(("b".into(), DismissReason::Esc)));
    assert!(q.dismiss_top(DismissReason::Esc).is_none());
    let (id, _) = q.push(ToastInput { id: None, ..toast("x", None) });
    assert_eq!(id, "toast-1");
}

#[test]
fn share_mode_masks_only_while_on_and_writes_once() {
    let mut s = ShareMode::from_stored(None);
    assert_eq!(s.shown("/Users/jin/a"), "/Users/jin/a");
    assert_eq!(s.shown_name("dauph"), "dauph");
    assert_eq!(s.shown_opt(None), None);
    assert_eq!(s.set(true), Some(StoreWrite::Set("1")));
    assert_eq!(s.set(true), None);
    assert_eq!(s.shown("C:\\Users\\dauph\\x"), "C:\\Users\\•••\\x");
    assert_eq!(s.shown("a@b.com"), "•••@•••");
    assert_eq!(s.shown_name("dauph"), "•••");
    assert_eq!(s.root_attr(), Some("on"));
    assert_eq!(s.toggle(), Some(StoreWrite::Remove));
    assert_eq!(s.root_attr(), None);
    assert!(ShareMode::from_stored(Some("1")).on());
    assert!(!ShareMode::from_stored(Some("0")).on());
}

fn report(forgotten: u64) -> Value {
    json!({
        "at": "2027-01-15T08:00:00.000Z", "idleMinutes": 60, "cores": 8,
        "sessions": [{ "sessionId": "s1", "pid": 100, "ramBytes": 10, "cpuPct": 1, "idleSinceMs": null, "forgotten": false }],
        "servers": [],
        "totals": { "ramBytes": 11, "cpuPct": 1, "forgotten": forgotten, "forgottenRamBytes": 0 },
        "conflicts": [{ "port": 5173, "sessionId": "s2", "at": 1800000000000u64, "holder": null }]
    })
}

#[test]
fn resources_view_takes_report_dismisses_conflicts_and_opens_on_port() {
    let mut v = ResourcesView::new();
    v.set_value(&json!({ "at": "x" }));
    assert!(v.report().is_none());
    v.set_value(&report(2));
    assert_eq!(v.forgotten(), 2);
    assert_eq!(v.by_session().get("s1").map(|s| s.pid), Some(100));
    assert_eq!(v.conflicts().len(), 1);
    v.dismiss_conflict("s2", 5173, 1_800_000_000_000);
    assert!(v.conflicts().is_empty());
    v.only_forgotten = true;
    v.show(Some("ports"), Some(5173));
    assert_eq!((v.open, v.tab.as_str(), v.focus_port, v.only_forgotten), (true, "ports", Some(5173), false));
    v.set_value(&Value::Null);
    assert_eq!(v.forgotten(), 0);
}

#[test]
fn resources_formats_follow_the_locale() {
    assert_eq!(format_bytes(Some(512.0 * 1024.0 * 1024.0), "en"), "512 MB");
    assert_eq!(format_bytes(Some(2.5 * 1024f64.powi(3)), "vi"), "2,5 GB");
    assert_eq!(format_bytes(Some(1000.0 * 1024.0 * 1024.0), "en"), "1,000 MB");
    assert_eq!(format_bytes(Some(1000.0 * 1024.0 * 1024.0), "vi"), "1.000 MB");
    assert_eq!(format_bytes(None, "en"), "-");
    assert_eq!(format_cpu(Some(0.25), "en"), "0.3 %");
    assert_eq!(format_cpu(Some(12.4), "vi"), "12 %");
    assert_eq!(format_cpu(Some(3.0), "en"), "3 %");
}

fn event(kind: &str, at: &str) -> ActivityEvent {
    serde_json::from_value(json!({ "id": at, "at": at, "kind": kind })).expect("event")
}

fn term(id: &str, status: &str, since: &str) -> AwayTerminal {
    AwayTerminal { id: id.into(), status: status.into(), status_since: Some(since.into()), live: true }
}

#[test]
fn away_stays_quiet_under_two_minutes_and_when_nothing_happened() {
    let mut t = AwayTracker::default();
    t.leave(1_000.0, None);
    t.leave(9_999.0, None);
    assert_eq!(t.away_since(), Some(1_000.0));
    let input = BackInput { now: 1_000.0 + AWAY_MIN_MS - 1.0, still_away: false, terminals: &[], loops: &[], limit_pct: None, activity: &[] };
    assert!(t.back(&input).is_none());
    assert_eq!(t.away_since(), None);
    t.leave(0.0, None);
    let input = BackInput { now: AWAY_MIN_MS, still_away: false, terminals: &[], loops: &[], limit_pct: None, activity: &[] };
    assert!(t.back(&input).is_none());
}

#[test]
fn away_reports_done_waiting_limit_and_activity() {
    let mut t = AwayTracker::default();
    t.note_status("a", "working");
    t.note_status("b", "working");
    t.leave(1_790_000_000_000.0, Some(40.0));
    t.note_status("a", "idle");
    t.note_status("b", "idle");
    t.note_status("b", "working");
    t.note_status("b", "idle");
    let terms = [term("a", "idle", ""), term("w2", "waiting", "2026-10-08T10:00:00.000Z"), term("w1", "waiting", "2026-10-08T09:00:00.000Z")];
    let events = [event("terminal.ended", "2026-10-08T10:05:00.000Z"), event("job.done", "2026-10-08T10:06:00.000Z")];
    let input = BackInput { now: 1_790_000_000_000.0 + 600_000.0, still_away: true, terminals: &terms, loops: &["loop-1".to_string()], limit_pct: Some(52.4), activity: &events };
    assert!(t.back(&input).is_none());
    assert!(t.away_since().is_some());
    let s = t.back(&BackInput { still_away: false, ..input }).expect("summary");
    assert_eq!(s.waiting, ["w1", "w2"]);
    assert_eq!(s.done, ["a"]);
    assert_eq!(s.loops, ["loop-1"]);
    assert_eq!(s.limit_delta, Some(12.0));
    assert_eq!(s.activity.ended, 1.0);
    assert_eq!(s.activity.jobs_done, 1.0);
}

fn facts(rail: &str, waiting: Option<&str>) -> impl Fn(&Pane) -> PaneFacts {
    let (rail, waiting) = (rail.to_string(), waiting.map(String::from));
    move |p: &Pane| PaneFacts { title: format!("title {}", p.key), rail: rail.clone(), busy: rail == "working", subagents: 1.0, waiting_for: waiting.clone(), branch: None }
}

fn term_pane(key: &str) -> Pane {
    let mut p = Pane::new(key, "claude", PaneState::Running);
    p.cwd = Some("C:\\work\\A".into());
    p.session_id = Some(format!("pty-{key}"));
    p.terminal_id = Some(format!("term-{key}"));
    p
}

fn view(key: &str, kind: PaneKind, path: Option<&str>) -> Pane {
    let mut p = Pane::new(key, "shell", PaneState::Running);
    p.kind = Some(kind);
    p.path = path.map(String::from);
    p.root = Some("C:\\work\\A".into());
    p.url = Some("https://secret.example".into());
    p
}

fn tab(key: &str, root: core_vm::workspace::layout::LayoutNode) -> Tab {
    let focus = core_vm::workspace::layout::leaves(&root).first().cloned().unwrap_or_default();
    Tab { key: key.into(), root, focus, project: None, name: None, folded: None, zoom: None }
}

fn states() -> Vec<(&'static str, RemoteSnapshot)> {
    let menu = json!({ "sig": "abc", "kind": "permission", "items": [] });
    let inbox = |_: &Pane| Some(RemoteInbox { reason: InboxReason::Clash, since: Some("2026-11-20T01:00:00Z".into()), file: Some("src/a.ts".into()), peer: None });
    let one = |panes: Vec<Pane>, tabs: Vec<Tab>, closed: f64, rail: &str, waiting: Option<&str>| {
        let f = facts(rail, waiting);
        build_summary(&SummaryInput { tabs: &tabs, panes: &panes, closed_count: closed, facts: &f, inbox: None, menu: None, snoozed: None }, 3.0)
    };
    let p1 = term_pane("p1");
    let p2 = term_pane("p2");
    let both = split(SplitDir::Row, 0.5, leaf("p1"), leaf("p2"));
    let grouped = group(GroupMeta { name: Some("API".into()), tone: Some(2.0), folded: Some(true) }, "C:\\work\\A", both.clone());
    let mut zoomed = tab("t", both.clone());
    zoomed.zoom = Some("p1".into());
    zoomed.folded = Some(true);
    zoomed.name = Some("Main".into());
    let f = facts("asked", Some("permission prompt"));
    let with_menu = build_summary(
        &SummaryInput { tabs: &[tab("t", leaf("p1"))], panes: std::slice::from_ref(&p1), closed_count: 0.0, facts: &f, inbox: None, menu: Some(&|_: &Pane| Some(menu.clone())), snoozed: None },
        3.0,
    );
    let f2 = facts("idle", None);
    let with_inbox = build_summary(
        &SummaryInput { tabs: &[tab("t", leaf("p1"))], panes: std::slice::from_ref(&p1), closed_count: 0.0, facts: &f2, inbox: Some(&inbox), menu: None, snoozed: Some(&|_: &Pane| true) },
        3.0,
    );
    vec![
        ("empty", one(vec![], vec![], 0.0, "idle", None)),
        ("idle", one(vec![p1.clone()], vec![tab("t", leaf("p1"))], 0.0, "idle", None)),
        ("working", one(vec![p1.clone()], vec![tab("t", leaf("p1"))], 2.0, "working", None)),
        ("asked", one(vec![p1.clone()], vec![tab("t", leaf("p1"))], 0.0, "asked", Some("Deploy with token=abc123def456ghi now?"))),
        ("menu", with_menu),
        ("split", one(vec![p1.clone(), p2.clone()], vec![tab("t", both)], 0.0, "idle", None)),
        ("grouped", one(vec![p1.clone(), p2.clone()], vec![tab("t", grouped)], 0.0, "idle", None)),
        ("views", one(vec![view("f", PaneKind::File, Some("C:\\private\\x.txt")), view("c", PaneKind::Changes, None), view("l", PaneKind::Log, None), view("r", PaneKind::Run, None)], vec![tab("t", split(SplitDir::Col, 0.4, split(SplitDir::Row, 0.5, leaf("f"), leaf("c")), split(SplitDir::Row, 0.5, leaf("l"), leaf("r"))))], 0.0, "idle", None)),
        ("inbox_snoozed", with_inbox),
        ("zoomed_folded", one(vec![p1, p2], vec![zoomed], 5.0, "idle", None)),
    ]
}

#[test]
fn summary_contract_for_ten_workspace_states() {
    let all = states();
    assert_eq!(all.len(), 10);
    for (name, s) in &all {
        let v = serde_json::to_value(s).expect("json");
        assert_eq!(v["rev"].as_u64(), Some(3), "{name}");
        assert!(v["tabs"].is_array() && v["closedCount"].is_u64(), "{name}");
        let back: RemoteSnapshot = serde_json::from_value(v.clone()).expect("round trip");
        assert_eq!(&back, s, "{name}");
        assert_eq!(summary_hash(&back), summary_hash(s), "{name}");
        let text = v.to_string();
        for leak in ["secret.example", "private", "prefill", "pendingCommand", "abc123def456ghi"] {
            assert!(!text.contains(leak), "{name} leaks {leak}");
        }
        for tab in v["tabs"].as_array().expect("tabs") {
            for pane in tab["panes"].as_array().expect("panes") {
                assert!(pane["key"].is_string() && pane["state"].is_string() && pane["dirty"].is_boolean(), "{name}");
                assert!(pane["menu"].is_null() || pane["menu"].is_object(), "{name}");
                assert!(pane["question"].is_null() || pane["menu"].is_null(), "{name}");
            }
        }
    }
    let by = |n: &str| serde_json::to_value(&all.iter().find(|(k, _)| *k == n).expect("state").1).expect("json");
    assert_eq!(by("asked")["tabs"][0]["panes"][0]["question"], "Deploy with ••• now?");
    assert_eq!(by("asked")["tabs"][0]["panes"][0]["waitText"], "other");
    assert!(by("menu")["tabs"][0]["panes"][0]["question"].is_null());
    assert_eq!(by("menu")["tabs"][0]["panes"][0]["menu"]["sig"], "abc");
    assert_eq!(by("inbox_snoozed")["inbox"], true);
    assert_eq!(by("inbox_snoozed")["tabs"][0]["panes"][0]["snoozed"], true);
    assert_eq!(by("views")["tabs"][0]["panes"][0]["title"], "x.txt");
    assert_eq!(by("views")["tabs"][0]["panes"][1]["cwd"], "C:\\work\\A");
    assert_eq!(by("grouped")["tabs"][0]["groups"][0]["name"], "API");
    assert_eq!(by("zoomed_folded")["tabs"][0]["zoom"], "p1");
    assert_eq!(by("zoomed_folded")["closedCount"], 5);
    assert_eq!(by("empty")["tabs"], json!([]));
}

#[test]
fn summary_hash_ignores_rev_and_tracks_content() {
    let all = states();
    let (a, b) = (&all[1].1, &all[2].1);
    let mut moved = a.clone();
    moved.rev = 99.0;
    assert_eq!(summary_hash(a), summary_hash(&moved));
    assert_ne!(summary_hash(a), summary_hash(b));
}
