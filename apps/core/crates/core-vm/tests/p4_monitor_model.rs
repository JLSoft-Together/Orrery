use core_vm::derive::compact::{compact_view, duration_label, wait_display, CompactInput, CompactJob, CompactTerminal, LONG_WAIT_MS};
use core_vm::derive::inbox_answer::{AnswerMenu, AnswerMenuItem, MenuKind};
use core_vm::derive::provider::quiet_for;
use core_vm::derive::quota_eta::{ForecastMemo, QuotaSample};
use core_vm::derive::status::WaitReason;
use core_vm::menu_queue::{build_menu_toast_payload, MenuQueue, MenuToastAction, MenuToastRow};
use core_vm::sys_sample::{PollOp, SysPoll, SYS_POLL_MS};
use std::cell::RefCell;
use std::rc::Rc;

const NOW: f64 = 1_790_000_000_000.0;

fn iso(ms: f64) -> String {
    let secs = (ms / 1000.0) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", rem / 3600, (rem % 3600) / 60, rem % 60)
}

fn term(id: &str, status: &str, ago_ms: f64) -> CompactTerminal {
    CompactTerminal { id: id.into(), title: id.into(), status: status.into(), status_since: Some(iso(NOW - ago_ms)), ..CompactTerminal::default() }
}

fn view(terminals: &[CompactTerminal], jobs: &[CompactJob], snoozed: &dyn Fn(&str) -> Option<f64>) -> core_vm::derive::compact::CompactView {
    let tool = |id: &str| (id == "perm").then(|| "Bash".to_string());
    compact_view(&CompactInput { now_ms: NOW, terminals, jobs, tool_of: &tool, snoozed_until: snoozed })
}

#[test]
fn compact_groups_by_status_and_sorts_by_age_then_title() {
    let t = [term("b", "waiting", 60_000.0), term("a", "waiting", 120_000.0), term("w2", "working", 1000.0), term("w1", "working", 9000.0), term("i", "idle", 5000.0), term("e", "error", 100.0)];
    let v = view(&t, &[], &|_| None);
    assert_eq!(v.waiting.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(v.working.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["w1", "w2"]);
    assert_eq!(v.others.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["i", "e"]);
    assert_eq!(v.active_waiting, 2.0);
}

#[test]
fn compact_marks_a_wait_of_five_minutes_as_long() {
    let t = [term("short", "waiting", LONG_WAIT_MS - 1000.0), term("long", "waiting", LONG_WAIT_MS), term("run", "working", LONG_WAIT_MS * 3.0)];
    let v = view(&t, &[], &|_| None);
    let by = |id: &str| v.waiting.iter().chain(&v.working).find(|r| r.id == id).map(|r| r.long);
    assert_eq!(by("short"), Some(false));
    assert_eq!(by("long"), Some(true));
    assert_eq!(by("run"), Some(false));
}

#[test]
fn compact_puts_snoozed_last_and_does_not_count_them() {
    let t = [term("old", "waiting", 600_000.0), term("new", "waiting", 1000.0)];
    let v = view(&t, &[], &|id| (id == "old").then_some(NOW + 900_000.0));
    assert_eq!(v.waiting.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["new", "old"]);
    assert_eq!(v.waiting[1].snoozed_until, Some(NOW + 900_000.0));
    assert_eq!(v.active_waiting, 1.0);
}

#[test]
fn compact_shows_blocked_jobs_with_the_waiting_group() {
    let jobs = [CompactJob { id: "j1".into(), name: Some("Nightly".into()), state_since: Some(iso(NOW - 400_000.0)) }, CompactJob { id: "j2".into(), name: None, state_since: None }];
    let v = view(&[term("t", "waiting", 10_000.0)], &jobs, &|_| None);
    let job = v.waiting.iter().find(|r| r.id == "job:j1").expect("job row");
    assert!(job.job && job.long && !job.can_jump);
    assert_eq!(job.title, "Nightly");
    assert_eq!(job.detail_key, Some("jobs.blockedReason"));
    assert_eq!(job.elapsed.as_deref(), Some("6m 40s"));
    let nameless = v.waiting.iter().find(|r| r.id == "job:j2").expect("job row");
    assert_eq!(nameless.title, "j2");
    assert!(!nameless.long && nameless.elapsed.is_none());
    assert_eq!(v.waiting.last().map(|r| r.id.as_str()), Some("job:j2"));
}

#[test]
fn compact_waiting_detail_names_the_reason_and_tool() {
    let mut perm = term("perm", "waiting", 1000.0);
    perm.waiting_for = Some("permission prompt".into());
    let mut ask = term("ask", "waiting", 2000.0);
    ask.waiting_for = Some("input needed".into());
    let mut other = term("other", "waiting", 3000.0);
    other.waiting_for = Some("custom wait".into());
    let v = view(&[perm, ask, other], &[], &|_| None);
    let by = |id: &str| v.waiting.iter().find(|r| r.id == id).expect("row").clone();
    assert_eq!((by("perm").detail_key, by("perm").detail_tool.as_deref(), by("perm").reason), (Some("wait.permissionTool"), Some("Bash"), Some(WaitReason::Permission)));
    assert_eq!((by("ask").detail_key, by("ask").reason), (Some("wait.question"), Some(WaitReason::Question)));
    assert_eq!((by("other").detail.as_deref(), by("other").reason), (Some("custom wait"), None));
}

#[test]
fn compact_non_waiting_detail_is_the_branch_and_badge_follows_provider() {
    let mut t = term("w", "working", 1000.0);
    t.git_branch = Some("main".into());
    t.provider = Some(core_store::model::Provider::Codex);
    t.entrypoint = Some("tui".into());
    t.process_id = Some(42.0);
    t.alias = Some("My name".into());
    let v = view(&[t], &[], &|_| None);
    let r = &v.working[0];
    assert_eq!((r.detail.as_deref(), r.title.as_str(), r.can_jump, r.mode.as_deref()), (Some("main"), "My name", true, Some("tui")));
    assert_eq!(r.badge, Some(core_store::model::Provider::Codex));
}

#[test]
fn compact_empty_and_missing_since() {
    let v = view(&[], &[], &|_| None);
    assert!(v.waiting.is_empty() && v.working.is_empty() && v.others.is_empty());
    let mut t = term("x", "waiting", 0.0);
    t.status_since = None;
    let v = view(&[t, term("y", "waiting", 1000.0)], &[], &|_| None);
    assert_eq!(v.waiting.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["y", "x"]);
    assert!(!v.waiting[1].long);
}

#[test]
fn wait_display_and_duration_follow_the_web_text() {
    assert!(wait_display(None, None).is_none());
    assert_eq!(wait_display(Some("permission prompt"), Some("ExitPlanMode")).and_then(|w| w.key), Some("wait.plan"));
    assert_eq!(wait_display(Some("sandbox request"), None).and_then(|w| w.key), Some("wait.permission"));
    assert_eq!(duration_label(Some(&iso(NOW - 45_000.0)), NOW).as_deref(), Some("45s"));
    assert_eq!(duration_label(Some(&iso(NOW - 125_000.0)), NOW).as_deref(), Some("2m 05s"));
    assert_eq!(duration_label(Some(&iso(NOW - 3_725_000.0)), NOW).as_deref(), Some("1h 02m"));
    assert_eq!(duration_label(Some("nope"), NOW), None);
    assert_eq!(duration_label(Some(&iso(NOW + 5000.0)), NOW).as_deref(), Some("0s"));
}

fn menu(labels: &[&str]) -> AnswerMenu {
    AnswerMenu {
        kind: MenuKind::Permission,
        agent: "claude".into(),
        items: labels.iter().enumerate().map(|(i, l)| AnswerMenuItem { index: i as i64 + 1, label: (*l).into(), row: 5 + i as i64, is_other: false, is_submit: false }).collect(),
        numbered: true,
    }
}

#[test]
fn menu_queue_orders_by_start_then_key_and_keeps_since_while_the_question_stays() {
    let mut q = MenuQueue::default();
    q.report("c", Some((menu(&["Yes", "No"]), "c".into())), 30.0);
    q.report("a", Some((menu(&["Yes", "No"]), "a".into())), 20.0);
    q.report("b", Some((menu(&["Yes", "No"]), "b".into())), 20.0);
    assert_eq!(q.entries().iter().map(|e| e.pane_key.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
    q.report("a", Some((menu(&["Yes", "No"]), "a".into())), 99.0);
    assert_eq!(q.entry_of("a").map(|e| e.since), Some(20.0));
    q.report("a", Some((menu(&["Yes", "No", "Maybe"]), "a".into())), 99.0);
    assert_eq!(q.entry_of("a").map(|e| e.since), Some(99.0));
    q.report("a", None, 100.0);
    assert_eq!(q.count(), 2);
    assert_eq!(q.next(Some("b")).as_deref(), Some("c"));
    assert_eq!(q.next(Some("c")).as_deref(), Some("b"));
    assert_eq!(q.next(None).as_deref(), Some("b"));
}

#[test]
fn menu_queue_types_a_key_only_for_a_matching_signature() {
    let picked = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut q = MenuQueue::default();
    let sink = Rc::clone(&picked);
    let id = q.register("a", Box::new(move |item| sink.borrow_mut().push(item.label.clone())));
    let m = menu(&["Yes", "No"]);
    let sig = core_vm::derive::inbox_answer::menu_sig(&m, "Q?");
    q.report("a", Some((m, "Q?".into())), 1.0);
    let act = |pane: &str, sig: &str, index: i64| MenuToastAction::Answer { pane_key: pane.into(), sig: sig.into(), index };
    assert!(!q.answer_toast(&act("a", "stale000", 1)));
    assert!(!q.answer_toast(&act("gone", &sig, 1)));
    assert!(!q.answer_toast(&act("a", &sig, 9)));
    assert!(picked.borrow().is_empty());
    assert!(q.answer_toast(&act("a", &sig, 2)));
    assert_eq!(*picked.borrow(), ["No"]);
    assert!(!q.answer_toast(&MenuToastAction::Open { pane_key: "a".into(), sig }));
    q.unregister("a", id + 1);
    assert_eq!(q.count(), 0);
    q.report("a", Some((menu(&["Yes"]), "Q".into())), 1.0);
    assert!(!q.answer_toast(&act("a", "x", 1)));
}

#[test]
fn menu_toast_payload_is_empty_when_disabled_and_options_only_when_safe() {
    let row = |key: &str, labels: &[&str]| MenuToastRow { pane_key: key.into(), menu: menu(labels), question: "Q".into(), title: "t".into(), place: "p".into(), terminal_id: None };
    let off = build_menu_toast_payload(false, "Open", "Dismiss", &[row("a", &["Yes"])]);
    assert!(!off.enabled && off.entries.is_empty());
    let on = build_menu_toast_payload(true, "Open", "Dismiss", &[row("a", &["Yes", "No"]), row("b", &["1", "2", "3", "4"])]);
    assert_eq!(on.entries[0].options.as_ref().map(Vec::len), Some(2));
    assert!(on.entries[1].options.is_none());
}

#[test]
fn sys_poll_runs_only_while_watched_and_visible() {
    let mut p = SysPoll::new(true, true);
    assert_eq!(p.start(), vec![PollOp::Refresh]);
    assert!(p.start().is_empty());
    assert!(p.begin_refresh());
    assert!(!p.begin_refresh());
    assert_eq!(p.refresh_done(), vec![PollOp::Schedule(SYS_POLL_MS)]);
    assert_eq!(p.set_visible(false), vec![PollOp::Cancel]);
    assert!(p.timer_fired().is_empty());
    assert_eq!(p.set_visible(true), vec![PollOp::Refresh]);
    assert_eq!(p.stop(), (vec![], false));
    assert_eq!(p.stop(), (vec![], true));
    assert_eq!(p.stop(), (vec![], false));
    assert!(p.timer_fired().is_empty());
}

#[test]
fn sys_poll_is_inert_without_a_sampler_and_stops_the_timer_on_last_stop() {
    let mut off = SysPoll::new(false, true);
    assert!(off.start().is_empty());
    assert!(!off.begin_refresh());
    let mut p = SysPoll::new(true, true);
    p.start();
    p.begin_refresh();
    p.refresh_done();
    assert_eq!(p.stop(), (vec![PollOp::Cancel], true));
}

#[test]
fn forecast_memo_reuses_a_value_within_the_same_minute() {
    let s = |m: f64, pct: f64| QuotaSample { at: 1_795_370_400_000.0 + m * 60_000.0, pct };
    let samples = [s(0.0, 40.0), s(20.0, 50.0)];
    let now = 1_795_370_400_000.0 + 20.0 * 60_000.0;
    let reset = Some(now + 5.0 * 3_600_000.0);
    let mut memo = ForecastMemo::default();
    let first = memo.get("k", &samples, now, reset);
    assert_eq!(first, Some(now + 100.0 * 60_000.0));
    assert_eq!(memo.get("k", &samples, now + 10_000.0, reset), first);
    let more = [s(0.0, 40.0), s(20.0, 50.0), s(21.0, 90.0)];
    assert_ne!(memo.get("k", &more, now + 90_000.0, reset), first);
}

#[test]
fn quiet_for_needs_a_working_session_past_the_threshold() {
    let at = iso(NOW);
    assert_eq!(quiet_for(true, Some(&at), NOW + 9.0 * 60_000.0, 10.0), None);
    assert_eq!(quiet_for(true, Some(&at), NOW + 11.0 * 60_000.0, 10.0), Some(11.0 * 60_000.0));
    assert_eq!(quiet_for(true, Some(&at), NOW + 11.0 * 60_000.0, 0.0), None);
    assert_eq!(quiet_for(false, Some(&at), NOW + 60.0 * 60_000.0, 10.0), None);
    assert_eq!(quiet_for(true, None, NOW, 10.0), None);
}
