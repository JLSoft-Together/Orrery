use core_vm::accounts::chip::PROVIDERS;
use core_vm::accounts::expiry::{LoginExpiry, login_expiry};
use core_vm::accounts::view::{AUTO_PICK, AccountGroup, SYSTEM_ID, can_auto, normalize_group, selected_id};
use gpui::{AnyWeakEntity, App, Global};
use serde_json::{Value, json};

pub const LIST: &str = "ccm:accounts-list";
pub const ADD: &str = "ccm:accounts-add";
pub const RELOGIN: &str = "ccm:accounts-relogin";
pub const CANCEL: &str = "ccm:accounts-cancel";
pub const PICK: &str = "ccm:accounts-pick";
pub const REMOVE: &str = "ccm:accounts-remove";
pub const EV_LOGIN: &str = "ccm:accounts-login";
pub const EV_CHANGED: &str = "ccm:accounts-changed";

pub fn providers() -> [&'static str; 2] {
    PROVIDERS
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Waiting,
    Done,
    Failed,
    Duplicate,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Login {
    pub provider: String,
    pub id: String,
    pub phase: Phase,
    pub reason: Option<String>,
}

impl Login {
    pub fn waiting(provider: &str, id: &str) -> Login {
        Login { provider: provider.to_owned(), id: id.to_owned(), phase: Phase::Waiting, reason: None }
    }

    pub fn key(&self) -> &'static str {
        match self.phase {
            Phase::Waiting => "w9.acc.login.waiting",
            Phase::Done => "w9.acc.login.done",
            Phase::Cancelled => "w9.acc.login.cancelled",
            Phase::Duplicate => "w9.acc.login.duplicate",
            Phase::Failed => match self.reason.as_deref() {
                Some("timeout") => "w9.acc.login.timeout",
                Some("listener") | Some("exit") => "w9.acc.login.exit",
                _ => "w9.acc.login.failed",
            },
        }
    }
}

pub fn login_event(v: &Value) -> Option<Login> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty());
    let phase = match s("state")? {
        "waiting" => Phase::Waiting,
        "done" => Phase::Done,
        "cancelled" => Phase::Cancelled,
        "duplicate" => Phase::Duplicate,
        _ => Phase::Failed,
    };
    let reason = if phase == Phase::Duplicate { None } else { s("reason").map(str::to_owned) };
    Some(Login { provider: s("provider")?.to_owned(), id: s("id")?.to_owned(), phase, reason })
}

pub fn merge_login(list: &mut Vec<Login>, l: Login) {
    list.retain(|x| x.provider != l.provider);
    list.push(l);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub logged_in: bool,
    pub system: bool,
    pub picked: bool,
    pub expiry: Option<LoginExpiry>,
}

impl Row {
    pub fn can_relogin(&self) -> bool {
        !self.system
    }

    pub fn can_remove(&self) -> bool {
        !self.system && !self.picked
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub provider: &'static str,
    pub auto: Option<bool>,
    pub rows: Vec<Row>,
}

pub fn group(v: &Value, provider: &'static str, now: f64) -> Group {
    let g: AccountGroup = normalize_group(v.get(provider).unwrap_or(&Value::Null));
    let sel = selected_id(&g);
    let rows = g
        .list
        .iter()
        .map(|a| Row {
            id: a.id.clone(),
            email: a.email.clone(),
            plan: a.plan.clone(),
            logged_in: a.logged_in,
            system: a.id == SYSTEM_ID,
            picked: a.id == sel,
            expiry: if a.logged_in { login_expiry(a.login_expires_at, now) } else { None },
        })
        .collect();
    Group { provider, auto: can_auto(&g).then_some(sel == AUTO_PICK), rows }
}

pub fn pick_args(provider: &str, id: &str) -> Vec<Value> {
    vec![json!(provider), json!(id)]
}

pub fn remove_args(provider: &str, id: &str, in_use: &[String]) -> Vec<Value> {
    vec![json!(provider), json!(id), json!(in_use)]
}

#[derive(Default)]
pub struct InUse {
    panes: Vec<(AnyWeakEntity, String, String)>,
}

impl Global for InUse {}

impl InUse {
    pub fn record(&mut self, pane: AnyWeakEntity, provider: &str, account: &str) {
        self.panes.retain(|(p, _, _)| p.upgrade().is_some());
        self.panes.push((pane, provider.to_owned(), account.to_owned()));
    }

    pub fn ids(&self, provider: &str) -> Vec<String> {
        let mut out: Vec<String> = self.panes.iter().filter(|(p, pr, _)| pr == provider && p.upgrade().is_some()).map(|(_, _, a)| a.clone()).collect();
        out.sort();
        out.dedup();
        out
    }
}

pub fn record_in_use(cx: &mut App, pane: AnyWeakEntity, provider: &str, account: &str) {
    if PROVIDERS.contains(&provider) && !account.is_empty() {
        cx.default_global::<InUse>().record(pane, provider, account);
    }
}

pub fn in_use(cx: &App, provider: &str) -> Vec<String> {
    cx.try_global::<InUse>().map(|g| g.ids(provider)).unwrap_or_default()
}

pub fn added_id(v: &Value) -> Option<String> {
    v.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

pub fn err_key(code: &str) -> &'static str {
    match code {
        "busy" => "w9.acc.err.busy",
        "system" => "w9.acc.err.system",
        "unknown" => "w9.acc.err.unknown",
        "nobinary" => "w9.acc.err.nobinary",
        "io" => "w9.acc.err.io",
        _ => "w9.acc.err.failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply() -> Value {
        json!({
            "claude": {"pick": "b1", "accessToken": "sk-secret", "list": [
                {"id": "system", "email": "a@x.io", "loggedIn": true, "homeKey": "system"},
                {"id": "b1", "email": "b@x.io", "plan": "max", "loggedIn": true, "homeKey": "hb", "loginExpiresAt": 1_000_000.0 + 7_200_000.0},
                {"id": "c1", "email": "c@x.io", "loggedIn": false, "homeKey": "hc"}
            ]},
            "codex": {"pick": "auto", "list": []}
        })
    }

    #[test]
    fn group_marks_pick_system_and_expiry() {
        let g = group(&reply(), "claude", 1_000_000.0);
        assert_eq!(g.rows.len(), 3);
        assert_eq!(g.auto, Some(false));
        let b = &g.rows[1];
        assert!(b.picked && !b.system && b.expiry.is_some());
        assert!(!b.can_remove() && b.can_relogin());
        assert!(g.rows[0].system && !g.rows[0].can_relogin() && !g.rows[0].can_remove());
        assert!(g.rows[2].can_remove() && g.rows[2].expiry.is_none());
    }

    #[test]
    fn codex_falls_back_to_system_when_auto_is_not_possible() {
        let g = group(&reply(), "codex", 0.0);
        assert_eq!(g.auto, None);
        assert_eq!(g.rows.len(), 1);
        assert!(g.rows[0].system && g.rows[0].picked);
    }

    #[test]
    fn login_events_map_to_phases_and_keys() {
        let l = login_event(&json!({"provider": "claude", "id": "x", "state": "failed", "reason": "timeout"})).unwrap();
        assert_eq!((l.phase, l.key()), (Phase::Failed, "w9.acc.login.timeout"));
        let d = login_event(&json!({"provider": "codex", "id": "y", "state": "duplicate", "reason": "b@x.io"})).unwrap();
        assert_eq!((d.phase, d.reason.clone()), (Phase::Duplicate, None));
        assert!(login_event(&json!({"provider": "claude", "state": "done"})).is_none());
        let mut list = vec![Login::waiting("claude", "x")];
        merge_login(&mut list, login_event(&json!({"provider": "claude", "id": "x", "state": "done"})).unwrap());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].key(), "w9.acc.login.done");
    }

    #[test]
    fn args_and_errors() {
        assert_eq!(remove_args("claude", "c1", &[]), vec![json!("claude"), json!("c1"), json!([])]);
        assert_eq!(remove_args("codex", "c1", &["c1".into()]), vec![json!("codex"), json!("c1"), json!(["c1"])]);
        assert_eq!(added_id(&json!({"id": "n1"})).as_deref(), Some("n1"));
        assert_eq!(added_id(&Value::Null), None);
        assert_eq!(err_key("nobinary"), "w9.acc.err.nobinary");
        assert_eq!(err_key("zzz"), "w9.acc.err.failed");
    }
}
