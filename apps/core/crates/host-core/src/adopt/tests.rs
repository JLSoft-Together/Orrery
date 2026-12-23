use std::sync::Mutex;

use core_procs::stop::Stop;
use serde_json::{json, Value};

use super::flow::World;
use super::plan::*;
use super::real::record_check;
use super::Adopter;

struct Fake {
    now: Mutex<i64>,
    facts: Mutex<Option<Facts>>,
    alive: Mutex<bool>,
    verify: Mutex<Result<(), &'static str>>,
    stop: Mutex<Stop>,
    stops: Mutex<Vec<u32>>,
    events: Mutex<Vec<Value>>,
}

fn facts(status: &str) -> Facts {
    Facts {
        terminal_id: "t1".into(),
        session_id: Some("0f8c2a8e-1111-4222-8333-944455556666".into()),
        preset: Some("claude"),
        status: status.into(),
        since: Some("2026-12-23T10:00:00Z".into()),
        pid: Some(4242),
        cwd: Some("F:/w/app".into()),
        title: "Fix login crash".into(),
        ended: false,
        in_pane: false,
        fresh: false,
    }
}

impl Fake {
    fn new(status: &str) -> Fake {
        Fake { now: Mutex::new(1_000), facts: Mutex::new(Some(facts(status))), alive: Mutex::new(true), verify: Mutex::new(Ok(())), stop: Mutex::new(Stop::Sent), stops: Mutex::new(Vec::new()), events: Mutex::new(Vec::new()) }
    }
    fn status(&self, s: &str) {
        if let Some(f) = self.facts.lock().unwrap().as_mut() {
            f.status = s.into();
        }
    }
    fn advance(&self, ms: i64) {
        *self.now.lock().unwrap() += ms;
    }
    fn stops(&self) -> Vec<u32> {
        self.stops.lock().unwrap().clone()
    }
    fn stages(&self) -> Vec<String> {
        self.events.lock().unwrap().iter().map(|e| e["stage"].as_str().unwrap_or("").to_owned()).collect()
    }
}

impl World for Fake {
    fn now(&self) -> i64 {
        *self.now.lock().unwrap()
    }
    fn facts(&self, _t: &str) -> Option<Facts> {
        self.facts.lock().unwrap().clone()
    }
    fn alive(&self, _pid: u32, _start: Option<i64>) -> bool {
        *self.alive.lock().unwrap()
    }
    fn verify(&self, _flow: &Flow) -> Result<(), &'static str> {
        *self.verify.lock().unwrap()
    }
    fn stop(&self, pid: u32, _start: Option<i64>) -> Stop {
        self.stops.lock().unwrap().push(pid);
        *self.stop.lock().unwrap()
    }
    fn emit(&self, event: Value) {
        self.events.lock().unwrap().push(event);
    }
}

fn confirm(ad: &Adopter, w: &Fake) -> Flow {
    let f = w.facts("t1").unwrap();
    ad.confirm(w, Origin::Desktop, &f, Some(5), f.since.as_deref()).unwrap().0
}

#[test]
fn idle_session_stops_only_its_pid_then_opens_after_exit() {
    let w = Fake::new("idle");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert_eq!(flow.stage, Stage::Stopping);
    assert_eq!(w.stops(), [4242]);
    *w.alive.lock().unwrap() = false;
    assert!(!ad.tick_all(&w));
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Open);
    assert_eq!(w.stages(), ["waiting", "stopping", "open"]);
    let open = w.events.lock().unwrap().last().cloned().unwrap();
    assert_eq!((open["sessionId"].as_str(), open["preset"].as_str(), open["cwd"].as_str()), (Some("0f8c2a8e-1111-4222-8333-944455556666"), Some("claude"), Some("F:/w/app")));
}

#[test]
fn busy_session_waits_without_stopping_then_stops_once_idle() {
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert_eq!(flow.stage, Stage::Waiting);
    for _ in 0..5 {
        w.advance(1_000);
        assert!(ad.tick_all(&w));
    }
    assert!(w.stops().is_empty());
    w.status("idle");
    w.advance(1_000);
    ad.tick_all(&w);
    assert_eq!(w.stops(), [4242]);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Stopping);
}

#[test]
fn asking_session_never_stops_while_the_question_is_pending() {
    let w = Fake::new("waiting");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert_eq!(flow.stage, Stage::Asking);
    w.advance(60_000);
    ad.tick_all(&w);
    assert!(w.stops().is_empty());
    w.status("working");
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Waiting);
    w.status("idle");
    ad.tick_all(&w);
    assert_eq!(w.stops(), [4242]);
}

#[test]
fn a_session_that_exits_by_itself_while_waiting_opens_without_a_stop() {
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    *w.alive.lock().unwrap() = false;
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Open);
    assert!(w.stops().is_empty());
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    w.facts.lock().unwrap().as_mut().unwrap().ended = true;
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Open);
    assert!(w.stops().is_empty());
}

#[test]
fn waiting_ends_with_timeout_and_nothing_is_stopped() {
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    w.advance(WAIT_MAX_MS + 1);
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Failed("timeout"));
    assert!(w.stops().is_empty());
    assert_eq!(w.events.lock().unwrap().last().unwrap()["reason"], json!("timeout"));
}

#[test]
fn a_wrong_or_changed_pid_is_refused() {
    let w = Fake::new("idle");
    *w.verify.lock().unwrap() = Err("pid");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert_eq!(flow.stage, Stage::Failed("pid"));
    assert!(w.stops().is_empty());
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    w.facts.lock().unwrap().as_mut().unwrap().pid = Some(9999);
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Failed("pid"));
    let w = Fake::new("idle");
    *w.stop.lock().unwrap() = Stop::Mismatch;
    let flow = confirm(&Adopter::default(), &w);
    assert_eq!(flow.stage, Stage::Failed("pid"));
    let w = Fake::new("working");
    let f = w.facts("t1").unwrap();
    assert_eq!(Adopter::default().confirm(&w, Origin::Phone, &f, None, None).unwrap_err(), "pid");
    assert!(w.events.lock().unwrap().is_empty());
}

#[test]
fn a_new_turn_is_refused() {
    let w = Fake::new("idle");
    let f = w.facts("t1").unwrap();
    let ad = Adopter::default();
    assert_eq!(ad.confirm(&w, Origin::Telegram, &f, None, Some("2026-12-23T09:00:00Z")).unwrap_err(), "newTurn");
    assert!(w.events.lock().unwrap().is_empty());
    let w = Fake::new("working");
    let flow = confirm(&ad, &w);
    w.status("idle");
    *w.verify.lock().unwrap() = Err("newTurn");
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Failed("newTurn"));
    assert!(w.stops().is_empty());
}

#[test]
fn cancel_stops_waiting_but_not_a_stop_in_progress() {
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert_eq!(ad.cancel(&w, &flow.id).unwrap().stage, Stage::Canceled);
    assert!(!ad.tick_all(&w));
    assert!(w.stops().is_empty());
    assert_eq!(ad.cancel(&w, &flow.id).unwrap_err(), "notFound");
    let w = Fake::new("idle");
    let flow = confirm(&ad, &w);
    assert_eq!(ad.cancel(&w, "t1").unwrap_err(), "stopping");
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Stopping);
}

#[test]
fn an_agent_that_does_not_exit_in_10_seconds_fails_as_stuck() {
    let w = Fake::new("idle");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    w.advance(EXIT_MAX_MS - 1);
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Stopping);
    w.advance(2);
    ad.tick_all(&w);
    assert_eq!(ad.find(&flow.id).unwrap().stage, Stage::Failed("stuck"));
    assert_eq!(w.stops().len(), 1);
}

#[test]
fn a_second_confirm_reuses_the_live_flow_and_gone_opens_at_once() {
    let w = Fake::new("working");
    let ad = Adopter::default();
    let a = confirm(&ad, &w);
    let b = confirm(&ad, &w);
    assert_eq!(a.id, b.id);
    assert_eq!(ad.flows().len(), 1);
    let w = Fake::new("stale");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert_eq!(flow.stage, Stage::Open);
    assert!(ad.flows().is_empty());
    assert!(w.stops().is_empty());
}

#[test]
fn plans_follow_the_monitor_state() {
    assert_eq!(plan_of(None), Err("notFound"));
    assert_eq!(plan_of(Some(&facts("idle"))), Ok(Plan::Idle));
    assert_eq!(plan_of(Some(&facts("working"))), Ok(Plan::Busy));
    assert_eq!(plan_of(Some(&facts("waiting"))), Ok(Plan::Asking));
    assert_eq!(plan_of(Some(&facts("stale"))), Ok(Plan::Gone));
    assert_eq!(plan_of(Some(&Facts { in_pane: true, ..facts("idle") })), Err("inPane"));
    assert_eq!(plan_of(Some(&Facts { preset: None, ..facts("idle") })), Err("provider"));
    assert_eq!(plan_of(Some(&Facts { pid: None, ..facts("idle") })), Err("noPid"));
    assert_eq!(plan_of(Some(&Facts { cwd: Some(" ".into()), ..facts("idle") })), Err("noCwd"));
    assert_eq!(plan_of(Some(&Facts { session_id: None, ..facts("idle") })), Err("noSession"));
}

#[test]
fn registry_record_must_name_the_session_and_be_idle() {
    let sid = "0f8c2a8e-1111-4222-8333-944455556666";
    let ft = 134_358_400_013_081_891u64;
    let ms = core_procs::start::filetime_ms(ft);
    let rec = json!({ "sessionId": sid, "status": "idle", "procStartFt": ft.to_string() });
    assert_eq!(record_check(Some(&rec), sid, Some(ms)), Ok(()));
    assert_eq!(record_check(Some(&rec), sid, Some(ms + 5_000)), Err("pid"));
    assert_eq!(record_check(Some(&rec), "other", Some(ms)), Err("session"));
    assert_eq!(record_check(None, sid, Some(ms)), Err("session"));
    assert_eq!(record_check(Some(&json!({ "sessionId": sid, "status": "busy" })), sid, None), Err("newTurn"));
    assert_eq!(record_check(Some(&json!({ "sessionId": sid, "status": "waiting" })), sid, None), Err("newTurn"));
    assert_eq!(record_check(Some(&json!({ "sessionId": sid, "procStart": "Thu Oct  8 03:01:22 2026" })), sid, Some(1)), Ok(()));
}

#[test]
fn a_dead_agent_process_is_not_external_after_its_pane_closes() {
    let cands = vec![("live".to_owned(), 40), ("dead".to_owned(), 77)];
    let parents = [(40, 30), (30, 1), (1, 0)];
    assert_eq!(super::external::external_ids(&cands, &parents, &[]), ["live"]);
    assert_eq!(super::external::external_ids(&cands, &[], &[]), ["live", "dead"]);
}

#[test]
fn pane_links_ancestors_and_process_names() {
    let parents = [(40, 30), (30, 20), (20, 10), (10, 1), (1, 0)];
    assert!(in_pane(40, &parents, &[20]));
    assert!(!in_pane(40, &parents, &[99]));
    assert!(!in_pane(40, &[(40, 40)], &[99]));
    assert!(is_ancestor(20, 40, &parents));
    assert!(!is_ancestor(40, 20, &parents));
    assert!(agent_name_ok("claude", "claude.exe"));
    assert!(agent_name_ok("claude", "C:\\nvm\\node.exe"));
    assert!(agent_name_ok("codex", "codex"));
    assert!(!agent_name_ok("claude", "pwsh.exe"));
    assert!(!agent_name_ok("codex", "claude.exe"));
    assert!(!agent_name_ok("shell", "claude"));
}

#[test]
fn external_ids_are_sent_only_when_they_change() {
    let ad = Adopter::default();
    let parents = vec![(40, 20), (50, 99)];
    let cands = vec![("a".to_owned(), 40), ("b".to_owned(), 50)];
    assert_eq!(ad.external_update(cands.clone(), vec![20], || parents.clone()), Some(vec!["b".to_owned()]));
    assert_eq!(ad.external_update(cands.clone(), vec![20], || panic!("no recompute")), None);
    assert!(ad.is_external("b") && !ad.is_external("a"));
    assert_eq!(ad.external_update(cands, vec![], || parents.clone()), Some(vec!["a".to_owned(), "b".to_owned()]));
    assert_eq!(ad.external_update(Vec::new(), vec![], Vec::new), Some(Vec::new()));
}

#[test]
fn wait_returns_on_a_stage_change_or_the_deadline() {
    let w = Fake::new("working");
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    let got = ad.wait(&flow.id, std::time::Duration::from_millis(30), std::time::Duration::from_millis(5)).unwrap();
    assert_eq!(got.stage, Stage::Waiting);
    ad.cancel(&w, &flow.id).unwrap();
    assert_eq!(ad.wait(&flow.id, std::time::Duration::from_secs(5), std::time::Duration::from_millis(5)).unwrap().stage, Stage::Canceled);
    assert!(ad.wait("nope", std::time::Duration::from_millis(1), std::time::Duration::from_millis(1)).is_none());
}

#[test]
fn claude_terminal_without_provider_is_an_external_candidate() {
    let term = |v: Value| serde_json::from_value::<core_store::model::TerminalSession>(v).unwrap();
    let claude = term(json!({ "id": "t1", "title": "a", "status": "idle", "processId": 4100, "claudeSessionId": "s1" }));
    let codex = term(json!({ "id": "t2", "title": "b", "status": "idle", "processId": 4200, "codexSessionId": "c1" }));
    let shell = term(json!({ "id": "t3", "title": "c", "status": "idle", "processId": 4300 }));
    assert_eq!(terminal_preset(&claude), Some("claude"));
    assert_eq!(terminal_preset(&codex), Some("codex"));
    assert_eq!(terminal_preset(&shell), None);
    let cands = super::external::candidates([&claude, &codex, &shell].into_iter());
    assert_eq!(cands, vec![("t1".to_owned(), 4100), ("t2".to_owned(), 4200)]);
    let f = super::real::facts_of(&claude, false);
    assert_eq!((f.preset, f.session_id.as_deref()), (Some("claude"), Some("s1")));
}
#[test]
fn a_session_without_a_log_is_fresh_and_says_so_in_the_plan_and_flow() {
    let root = std::env::temp_dir().join(format!("ccm-adopt-fresh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (projects, sessions) = (root.join("projects"), root.join("sessions"));
    let sid = "0f8c2a8e-1111-4222-8333-944455556666";
    assert!(!super::real::has_log(&projects, &sessions, "claude", sid, Some("F:/w/app")));
    assert!(!super::real::has_log(&projects, &sessions, "codex", sid, Some("F:/w/app")));
    let dir = projects.join(core_transcript::tracker::cwd_slug("F:/w/app"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{sid}.jsonl")), "{}\n").unwrap();
    assert!(super::real::has_log(&projects, &sessions, "claude", sid, Some("F:/w/app")));
    let day = sessions.join("2026").join("12").join("23");
    std::fs::create_dir_all(&day).unwrap();
    std::fs::write(day.join(format!("rollout-2026-12-23T10-00-00-{sid}.jsonl")), "{}\n").unwrap();
    assert!(super::real::has_log(&projects, &sessions, "codex", sid, None));
    let fresh = Facts { fresh: true, ..facts("idle") };
    assert_eq!(plan_reply(Plan::Idle, &fresh)["fresh"], json!(true));
    assert_eq!(plan_reply(Plan::Idle, &facts("idle"))["fresh"], json!(false));
    let w = Fake::new("idle");
    *w.facts.lock().unwrap() = Some(fresh.clone());
    let ad = Adopter::default();
    let flow = confirm(&ad, &w);
    assert!(flow.fresh);
    *w.alive.lock().unwrap() = false;
    ad.tick_all(&w);
    let open = w.events.lock().unwrap().last().cloned().unwrap();
    assert_eq!((open["stage"].as_str(), open["fresh"].as_bool()), (Some("open"), Some(true)));
    let _ = std::fs::remove_dir_all(root);
}
