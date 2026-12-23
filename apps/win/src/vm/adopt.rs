use crate::vm::launch::{LaunchAgent, LaunchRequest, WorktreeChoice};
use core_vm::workspace::templates::LaunchOptions;
use crate::vm::machines::LOCAL_ID;
use serde_json::{Value, json};
use std::collections::HashSet;

pub const CHANNEL: &str = "ccm:session-adopt";
pub const EVENT: &str = "ccm:session-adopt-event";
pub const ASK_EVENT: &str = "win:session-adopt-ask";
pub const FRESH_KEY: &str = "adopt.fresh";
pub const FRESH_IDLE_KEY: &str = "adopt.fresh.idle";
pub const FRESH_GONE_KEY: &str = "adopt.fresh.gone";

#[derive(Default)]
pub struct ExternalSet(pub HashSet<String>);

impl gpui::Global for ExternalSet {}

pub fn is_external(cx: &gpui::App, terminal_id: &str) -> bool {
    cx.try_global::<ExternalSet>().is_some_and(|s| s.0.contains(terminal_id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Idle,
    Busy,
    Asking,
    Gone,
}

impl Plan {
    pub fn parse(s: &str) -> Option<Plan> {
        Some(match s {
            "idle" => Plan::Idle,
            "busy" => Plan::Busy,
            "asking" => Plan::Asking,
            "gone" => Plan::Gone,
            _ => return None,
        })
    }

    pub fn keys(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Plan::Idle => ("adopt.idle.title", "adopt.idle.body", "adopt.open"),
            Plan::Busy => ("adopt.busy.title", "adopt.busy.body", "adopt.waitOpen"),
            Plan::Asking => ("adopt.asking.title", "adopt.asking.body", "adopt.waitOpen"),
            Plan::Gone => ("adopt.gone.title", "adopt.gone.body", "adopt.open"),
        }
    }

    pub fn body_keys(self, fresh: bool) -> Vec<&'static str> {
        match (self, fresh) {
            (Plan::Idle, true) => vec![FRESH_IDLE_KEY],
            (Plan::Gone, true) => vec![FRESH_GONE_KEY],
            (_, true) => vec![self.keys().1, FRESH_KEY],
            (_, false) => vec![self.keys().1],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub plan: Plan,
    pub terminal_id: String,
    pub title: String,
    pub stamp: Option<String>,
    pub fresh: bool,
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key) == Some(&Value::Bool(true))
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

pub fn error_of(v: &Value) -> Option<String> {
    (v.get("ok") != Some(&Value::Bool(true))).then(|| v.get("error").and_then(Value::as_str).unwrap_or("other").to_owned())
}

pub fn parse_started(v: &Value) -> Result<Started, String> {
    if let Some(e) = error_of(v) {
        return Err(e);
    }
    let plan = Plan::parse(v.get("plan").and_then(Value::as_str).unwrap_or("")).ok_or_else(|| "other".to_owned())?;
    Ok(Started { plan, terminal_id: text(v, "terminalId"), title: text(v, "title"), stamp: v.get("stamp").and_then(Value::as_str).map(str::to_owned), fresh: flag(v, "fresh") })
}

pub fn start_args(terminal_id: &str) -> Vec<Value> {
    vec![json!({ "op": "start", "terminalId": terminal_id })]
}

pub fn confirm_args(s: &Started) -> Vec<Value> {
    let mut req = json!({ "op": "confirm", "terminalId": s.terminal_id });
    if let Some(stamp) = &s.stamp {
        req["stamp"] = json!(stamp);
    }
    vec![req]
}

pub fn cancel_args(flow: &str) -> Vec<Value> {
    vec![json!({ "op": "cancel", "flow": flow })]
}

pub fn list_args() -> Vec<Value> {
    vec![json!({ "op": "list" })]
}

pub fn reason_key(code: &str) -> &'static str {
    match code {
        "notFound" => "adopt.r.notFound",
        "inPane" => "adopt.r.inPane",
        "provider" | "noSession" => "adopt.r.provider",
        "noCwd" => "adopt.r.noCwd",
        "pid" | "noPid" => "adopt.r.pid",
        "self" => "adopt.r.self",
        "unavailable" => "adopt.r.unavailable",
        "newTurn" => "adopt.r.newTurn",
        "session" => "adopt.r.session",
        "timeout" => "adopt.r.timeout",
        "stuck" => "adopt.r.stuck",
        "denied" => "adopt.r.denied",
        _ => "adopt.r.other",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    pub flow: String,
    pub terminal_id: String,
    pub session_id: String,
    pub preset: String,
    pub cwd: String,
    pub title: String,
    pub stage: String,
    pub reason: Option<String>,
    pub fresh: bool,
}

impl Flow {
    pub fn parse(v: &Value) -> Option<Flow> {
        let flow = text(v, "flow");
        let stage = text(v, "stage");
        (!flow.is_empty() && !stage.is_empty()).then(|| Flow {
            flow,
            terminal_id: text(v, "terminalId"),
            session_id: text(v, "sessionId"),
            preset: text(v, "preset"),
            cwd: text(v, "cwd"),
            title: text(v, "title"),
            stage,
            reason: v.get("reason").and_then(Value::as_str).map(str::to_owned),
            fresh: flag(v, "fresh"),
        })
    }

    pub fn live(&self) -> bool {
        matches!(self.stage.as_str(), "waiting" | "asking" | "stopping")
    }

    pub fn banner_key(&self) -> &'static str {
        match self.stage.as_str() {
            "asking" => "adopt.banner.asking",
            "stopping" => "adopt.banner.stopping",
            _ => "adopt.banner.waiting",
        }
    }

    pub fn launch(&self) -> Option<LaunchRequest> {
        let agent = match self.preset.as_str() {
            "claude" => LaunchAgent::Claude,
            "codex" => LaunchAgent::Codex,
            _ => return None,
        };
        if self.session_id.is_empty() || self.cwd.is_empty() {
            return None;
        }
        Some(LaunchRequest {
            machine: LOCAL_ID.to_owned(),
            cwd: Some(self.cwd.clone()),
            agent,
            model: None,
            worktree: WorktreeChoice::Root,
            options: LaunchOptions::default(),
            prefill: None,
            account: None,
            project: Some(self.cwd.clone()),
            resume: (!self.fresh).then(|| self.session_id.clone()),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    None,
    External,
    Live,
    Open(Flow),
    Canceled(Flow),
    Failed(Flow),
}

#[derive(Default)]
pub struct AdoptState {
    external: HashSet<String>,
    flows: Vec<Flow>,
    opened: HashSet<String>,
}

impl AdoptState {
    pub fn set_external(&mut self, ids: &[Value]) {
        self.external = ids.iter().filter_map(Value::as_str).map(str::to_owned).collect();
    }

    pub fn is_external(&self, terminal_id: &str) -> bool {
        self.external.contains(terminal_id)
    }

    pub fn external(&self) -> &HashSet<String> {
        &self.external
    }

    pub fn live(&self) -> &[Flow] {
        &self.flows
    }

    pub fn live_for(&self, terminal_id: &str) -> Option<&Flow> {
        self.flows.iter().find(|f| f.terminal_id == terminal_id)
    }

    pub fn apply(&mut self, v: &Value) -> Step {
        match v.get("kind").and_then(Value::as_str) {
            Some("external") => {
                self.set_external(v.get("ids").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]));
                Step::External
            }
            Some("flow") => match Flow::parse(v) {
                Some(f) => self.apply_flow(f),
                None => Step::None,
            },
            _ => Step::None,
        }
    }

    pub fn apply_flow(&mut self, f: Flow) -> Step {
        self.flows.retain(|x| x.flow != f.flow);
        if f.live() {
            self.flows.push(f);
            return Step::Live;
        }
        match f.stage.as_str() {
            "open" if self.opened.insert(f.flow.clone()) => {
                self.external.remove(&f.terminal_id);
                Step::Open(f)
            }
            "open" => Step::None,
            "canceled" => Step::Canceled(f),
            _ => Step::Failed(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow(stage: &str) -> Value {
        json!({ "kind": "flow", "flow": "adopt-1", "terminalId": "t1", "sessionId": "0f8c2a8e-1111-4222-8333-944455556666", "preset": "claude", "cwd": "F:/w/app", "title": "Fix login crash", "stage": stage })
    }

    #[test]
    fn a_flow_waits_then_opens_once_with_a_resume_launch() {
        let mut s = AdoptState::default();
        assert_eq!(s.apply(&json!({ "kind": "external", "ids": ["t1", "t2"] })), Step::External);
        assert!(s.is_external("t1") && s.is_external("t2"));
        assert_eq!(s.apply(&flow("waiting")), Step::Live);
        assert_eq!(s.live_for("t1").map(Flow::banner_key), Some("adopt.banner.waiting"));
        assert_eq!(s.apply(&flow("asking")), Step::Live);
        assert_eq!(s.live().len(), 1);
        assert_eq!(s.live()[0].banner_key(), "adopt.banner.asking");
        let Step::Open(f) = s.apply(&flow("open")) else { panic!("open") };
        assert!(s.live().is_empty() && !s.is_external("t1") && s.is_external("t2"));
        let req = f.launch().unwrap();
        assert_eq!((req.agent, req.resume.as_deref(), req.cwd.as_deref(), req.machine.as_str()), (LaunchAgent::Claude, Some("0f8c2a8e-1111-4222-8333-944455556666"), Some("F:/w/app"), LOCAL_ID));
        assert_eq!(s.apply(&flow("open")), Step::None);
    }

    #[test]
    fn cancel_and_failures_clear_the_banner() {
        let mut s = AdoptState::default();
        s.apply(&flow("waiting"));
        assert!(matches!(s.apply(&flow("canceled")), Step::Canceled(_)));
        assert!(s.live().is_empty());
        s.apply(&flow("stopping"));
        let mut failed = flow("failed");
        failed["reason"] = json!("stuck");
        let Step::Failed(f) = s.apply(&failed) else { panic!("failed") };
        assert_eq!(reason_key(f.reason.as_deref().unwrap()), "adopt.r.stuck");
        assert!(s.live().is_empty());
        assert_eq!(s.apply(&json!({ "kind": "flow" })), Step::None);
        assert_eq!(s.apply(&json!({ "kind": "other" })), Step::None);
    }

    #[test]
    fn start_replies_pick_the_confirm_texts() {
        let ok = json!({ "ok": true, "plan": "busy", "terminalId": "t1", "title": "Fix", "stamp": "s1" });
        let s = parse_started(&ok).unwrap();
        assert!(!s.fresh);
        assert!(parse_started(&json!({ "ok": true, "plan": "idle", "terminalId": "t1", "fresh": true })).unwrap().fresh);
        assert_eq!(s.plan.keys(), ("adopt.busy.title", "adopt.busy.body", "adopt.waitOpen"));
        assert_eq!(Plan::Idle.keys().2, "adopt.open");
        assert_eq!(Plan::Asking.keys().0, "adopt.asking.title");
        assert_eq!(confirm_args(&s), vec![json!({ "op": "confirm", "terminalId": "t1", "stamp": "s1" })]);
        assert_eq!(parse_started(&json!({ "ok": false, "error": "inPane" })), Err("inPane".to_owned()));
        assert_eq!(parse_started(&json!({ "ok": true, "plan": "weird" })), Err("other".to_owned()));
        assert_eq!(reason_key("noSession"), "adopt.r.provider");
        assert_eq!(reason_key("zzz"), "adopt.r.other");
    }

    #[test]
    fn a_codex_flow_launches_codex_and_an_unknown_preset_never_launches() {
        let mut v = flow("open");
        v["preset"] = json!("codex");
        assert_eq!(Flow::parse(&v).unwrap().launch().unwrap().agent, LaunchAgent::Codex);
        v["fresh"] = json!(true);
        let fresh = Flow::parse(&v).unwrap().launch().unwrap();
        assert_eq!((fresh.agent, fresh.resume, fresh.cwd.as_deref()), (LaunchAgent::Codex, None, Some("F:/w/app")));
        v["fresh"] = json!(false);
        v["preset"] = json!("shell");
        assert!(Flow::parse(&v).unwrap().launch().is_none());
        v["preset"] = json!("claude");
        v["cwd"] = json!("");
        assert!(Flow::parse(&v).unwrap().launch().is_none());
    }

    #[test]
    fn every_adopt_key_exists_in_both_catalogs_without_dash_or_middle_dot() {
        let en: serde_json::Map<String, Value> = serde_json::from_str(include_str!("../../i18n/x7/en.json")).unwrap();
        let vi: serde_json::Map<String, Value> = serde_json::from_str(include_str!("../../i18n/x7/vi.json")).unwrap();
        assert_eq!(en.keys().collect::<Vec<_>>(), vi.keys().collect::<Vec<_>>());
        for code in ["notFound", "inPane", "provider", "noCwd", "pid", "self", "unavailable", "newTurn", "session", "timeout", "stuck", "denied", "x"] {
            assert!(en.contains_key(reason_key(code)));
        }
        for p in [Plan::Idle, Plan::Busy, Plan::Asking, Plan::Gone] {
            let (a, b, c) = p.keys();
            assert!(en.contains_key(a) && en.contains_key(b) && en.contains_key(c));
        }
        for p in [Plan::Idle, Plan::Busy, Plan::Asking, Plan::Gone] {
            assert_eq!(p.body_keys(false), [p.keys().1]);
            assert!(p.body_keys(true).iter().all(|k| en.contains_key(*k)));
        }
        for p in [Plan::Idle, Plan::Gone] {
            assert!(!p.body_keys(true).contains(&p.keys().1), "a session without messages has no history to keep");
        }
        for v in en.values().chain(vi.values()) {
            let s = v.as_str().unwrap();
            assert!(!s.contains('\u{2014}') && !s.contains('\u{00b7}'));
        }
    }
}
