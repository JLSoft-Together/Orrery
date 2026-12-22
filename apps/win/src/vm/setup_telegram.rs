use super::pref_defs::{is_hm, shift_time};
use super::setup_secret::clean_detail;
use core_vm::telegram::{countdown, pair_link};
use serde_json::{Value, json};

pub const STATE: &str = "ccm:telegram-state";
pub const SET: &str = "ccm:telegram-set";
pub const PAIR: &str = "ccm:telegram-pair";
pub const UNPAIR: &str = "ccm:telegram-unpair";
pub const TEST: &str = "ccm:telegram-test";
pub const EVENT: &str = "ccm:telegram-event";
pub const BOTFATHER: &str = core_vm::telegram::BOTFATHER_URL;
pub const BRIEF_HOURS: [u64; 4] = [0, 1, 2, 4];
pub const TIME_STEP: i32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Token,
    Pair,
    Enable,
    Ready,
}

impl Step {
    pub const ALL: [Step; 4] = [Step::Token, Step::Pair, Step::Enable, Step::Ready];

    pub fn key(self) -> &'static str {
        match self {
            Step::Token => "w9.tele.step.token",
            Step::Pair => "w9.tele.step.pair",
            Step::Enable => "w9.tele.step.enable",
            Step::Ready => "w9.tele.step.ready",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quiet {
    pub enabled: bool,
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub enabled: bool,
    pub at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brief {
    pub morning: bool,
    pub hours: u64,
}

fn time(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).filter(|s| is_hm(s)).map(str::to_owned)
}

fn quiet(v: &Value) -> Option<Quiet> {
    Some(Quiet { enabled: v.get("enabled")?.as_bool()?, from: time(v, "from")?, to: time(v, "to")? })
}

fn summary(v: &Value) -> Option<Summary> {
    Some(Summary { enabled: v.get("enabled")?.as_bool()?, at: time(v, "at")? })
}

fn brief(v: &Value) -> Option<Brief> {
    Some(Brief { morning: v.get("morning")?.as_bool()?, hours: v.get("hours")?.as_u64().filter(|h| BRIEF_HOURS.contains(h))? })
}

pub fn step_quiet(at: &str, delta: i32, other: &str) -> String {
    let next = shift_time(at, delta);
    if next == other { shift_time(&next, delta) } else { next }
}

pub fn quiet_args(q: &Quiet) -> Vec<Value> {
    vec![json!({ "quiet": { "enabled": q.enabled, "from": q.from, "to": q.to } })]
}

pub fn summary_args(s: &Summary) -> Vec<Value> {
    vec![json!({ "summary": { "enabled": s.enabled, "at": s.at } })]
}

pub fn brief_args(b: Brief) -> Vec<Value> {
    vec![json!({ "brief": { "morning": b.morning, "hours": b.hours } })]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tele {
    pub configured: bool,
    pub keychain: bool,
    pub bot: Option<String>,
    pub owner: Option<String>,
    pub pair_code: Option<String>,
    pub pair_until: Option<f64>,
    pub enabled: bool,
    pub receiving: bool,
    pub last_error: Option<String>,
    pub quiet: Option<Quiet>,
    pub summary: Option<Summary>,
    pub brief: Option<Brief>,
}

fn text(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

pub fn parse(v: &Value) -> Tele {
    let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    Tele {
        configured: flag("configured"),
        keychain: v.get("keychain").and_then(Value::as_bool).unwrap_or(true),
        bot: text(v, "bot"),
        owner: v.get("owner").filter(|o| o.is_object()).map(|o| text(o, "name").unwrap_or_else(|| "?".into())),
        pair_code: text(v, "pairCode"),
        pair_until: v.get("pairUntil").and_then(Value::as_f64),
        enabled: flag("enabled"),
        receiving: flag("receiving"),
        last_error: text(v, "lastError").map(|e| clean_detail(&e, "")),
        quiet: v.get("quiet").and_then(quiet),
        summary: v.get("summary").and_then(summary),
        brief: v.get("brief").and_then(brief),
    }
}

impl Tele {
    pub fn step(&self) -> Step {
        if !self.configured {
            Step::Token
        } else if self.owner.is_none() {
            Step::Pair
        } else if !self.enabled {
            Step::Enable
        } else {
            Step::Ready
        }
    }

    pub fn done(&self, s: Step) -> bool {
        Step::ALL.iter().position(|x| *x == s) < Step::ALL.iter().position(|x| *x == self.step()) || (s == Step::Ready && self.step() == Step::Ready)
    }

    pub fn pairing(&self, now: f64) -> bool {
        self.owner.is_none() && self.pair_code.is_some() && self.pair_until.is_some_and(|u| u > now)
    }

    pub fn countdown(&self, now: f64) -> Option<String> {
        self.pairing(now).then(|| countdown(self.pair_until, now)).flatten()
    }

    pub fn link(&self) -> Option<String> {
        pair_link(self.bot.as_deref(), self.pair_code.as_deref())
    }

    pub fn bot_label(&self) -> Option<String> {
        self.bot.as_ref().map(|b| format!("@{b}"))
    }
}

pub fn token_args(token: &str) -> Vec<Value> {
    vec![json!({ "token": token })]
}

pub fn clear_token_args() -> Vec<Value> {
    vec![json!({ "token": "" })]
}

pub fn patch_args(key: &str, on: bool) -> Vec<Value> {
    let mut m = serde_json::Map::new();
    m.insert(key.to_owned(), json!(on));
    vec![Value::Object(m)]
}

pub fn state_of(reply: &Value) -> Option<&Value> {
    reply.get("state").filter(|s| s.is_object())
}

pub fn err_key(code: &str) -> &'static str {
    match code {
        "keychain" => "w9.tele.err.keychain",
        "invalid-token" => "w9.tele.err.token",
        "not-paired" => "w9.tele.err.notPaired",
        "offline" | "network" => "w9.tele.err.network",
        "invalid-project" => "w9.tele.err.project",
        "invalid-link" => "w9.tele.err.link",
        "too-many" => "w9.tele.err.tooMany",
        "no-rights" => "w9.tele.err.rights",
        _ => "w9.tele.err.failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_follow_token_pair_enable() {
        let mut t = parse(&json!({"configured": false}));
        assert_eq!(t.step(), Step::Token);
        assert!(!t.done(Step::Token));
        t = parse(&json!({"configured": true, "bot": "OrreryBot", "owner": null}));
        assert_eq!(t.step(), Step::Pair);
        assert!(t.done(Step::Token) && !t.done(Step::Pair));
        t = parse(&json!({"configured": true, "owner": {"id": 1, "name": "Jin"}, "enabled": false}));
        assert_eq!((t.step(), t.owner.as_deref()), (Step::Enable, Some("Jin")));
        t = parse(&json!({"configured": true, "owner": {"id": 1, "name": "Jin"}, "enabled": true}));
        assert_eq!(t.step(), Step::Ready);
        assert!(Step::ALL.iter().all(|s| t.done(*s)));
    }

    #[test]
    fn pairing_needs_a_live_code_and_no_owner() {
        let t = parse(&json!({"configured": true, "bot": "OrreryBot", "pairCode": "123456", "pairUntil": 70_000.0}));
        assert!(t.pairing(10_000.0));
        assert_eq!(t.countdown(10_000.0).as_deref(), Some("1:00"));
        assert!(!t.pairing(80_000.0));
        assert_eq!(t.link().as_deref(), Some("https://t.me/OrreryBot?start=123456"));
        assert_eq!(t.bot_label().as_deref(), Some("@OrreryBot"));
    }

    #[test]
    fn quiet_stepper_never_lands_on_the_other_end() {
        assert_eq!(step_quiet("22:00", 30, "22:30"), "23:00");
        assert_eq!(step_quiet("23:00", -30, "22:30"), "22:00");
        assert_eq!(step_quiet("23:30", 30, "00:00"), "00:30");
        assert_eq!(step_quiet("22:00", 30, "07:00"), "22:30");
    }

    #[test]
    fn time_options_parse_only_complete_values() {
        let t = parse(&json!({"quiet": {"enabled": true, "from": "23:00", "to": "07:00"}, "summary": {"enabled": false, "at": "21:00"}, "brief": {"morning": true, "hours": 2}}));
        assert_eq!(t.quiet, Some(Quiet { enabled: true, from: "23:00".into(), to: "07:00".into() }));
        assert_eq!(t.summary, Some(Summary { enabled: false, at: "21:00".into() }));
        assert_eq!(t.brief, Some(Brief { morning: true, hours: 2 }));
        let t = parse(&json!({"quiet": {"enabled": true, "from": "25:00", "to": "07:00"}, "summary": {"enabled": true}, "brief": {"morning": true, "hours": 3}}));
        assert_eq!((t.quiet, t.summary, t.brief), (None, None, None));
        assert_eq!(brief_args(Brief { morning: false, hours: 4 }), vec![json!({"brief": {"morning": false, "hours": 4}})]);
    }

    #[test]
    fn last_error_is_masked_and_args_never_echo_state() {
        let t = parse(&json!({"configured": true, "lastError": "401 for ghp_abcdefghijklmnopqrstuvwxyz0123456789"}));
        assert!(!t.last_error.unwrap().contains("ghp_abcdefghijklmnop"));
        assert_eq!(token_args("1:a"), vec![json!({"token": "1:a"})]);
        assert_eq!(clear_token_args(), vec![json!({"token": ""})]);
        assert_eq!(patch_args("enabled", true), vec![json!({"enabled": true})]);
        assert!(state_of(&json!({"ok": true, "state": {"configured": true}})).is_some());
        assert!(state_of(&json!({"ok": false, "error": "x"})).is_none());
        assert_eq!(err_key("invalid-token"), "w9.tele.err.token");
        assert_eq!(err_key("weird"), "w9.tele.err.failed");
    }
}
