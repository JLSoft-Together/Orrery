use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::vars::{expand_vars, PromptVar, VarContext};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct InsertTarget {
    pub agent: bool,
    pub live: bool,
    pub prefill: Option<String>,
    pub compact: Option<Value>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertPatch {
    pub prefill: String,
    pub prefill_now: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InsertRefusal {
    NoPane,
    NotAgent,
    Busy,
    Waiting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum InsertPlan {
    Ok { ok: bool, patch: InsertPatch, missing: Vec<PromptVar> },
    Refused { ok: bool, reason: InsertRefusal },
}

fn refuse(reason: InsertRefusal) -> InsertPlan {
    InsertPlan::Refused { ok: false, reason }
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false)) && v.as_str().is_none_or(|s| !s.is_empty()) && v.as_f64().is_none_or(|n| n != 0.0)
}

pub fn refusal_of(target: Option<&InsertTarget>) -> Option<InsertRefusal> {
    let Some(t) = target.filter(|t| t.live) else { return Some(InsertRefusal::NoPane) };
    if !t.agent {
        return Some(InsertRefusal::NotAgent);
    }
    if t.prefill.as_deref().is_some_and(|p| !p.is_empty()) || t.compact.as_ref().is_some_and(truthy) {
        return Some(InsertRefusal::Busy);
    }
    match t.status.as_deref() {
        Some("waiting") => Some(InsertRefusal::Waiting),
        Some(s) if !s.is_empty() && s != "idle" && s != "working" => Some(InsertRefusal::Busy),
        _ => None,
    }
}

pub fn plan_insert(target: Option<&InsertTarget>, body: &str, ctx: &VarContext) -> InsertPlan {
    if let Some(reason) = refusal_of(target) {
        return refuse(reason);
    }
    let e = expand_vars(body, ctx);
    InsertPlan::Ok { ok: true, patch: InsertPatch { prefill: e.text, prefill_now: true }, missing: e.missing }
}
