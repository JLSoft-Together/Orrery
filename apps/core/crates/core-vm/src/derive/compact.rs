use core_store::model::Provider;
use serde::{Deserialize, Serialize};

use super::provider::badge_of;
use super::status::{wait_reason, WaitReason};
use crate::collate::locale_compare;
use crate::entities::parse_ms;
use crate::remote::{ser_num, ser_opt_num};

pub const LONG_WAIT_MS: f64 = 5.0 * 60_000.0;
pub const SNOOZE_CHOICES: [u32; 2] = [15, 60];
const NO_SINCE: f64 = 9_007_199_254_740_991.0;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompactTerminal {
    pub id: String,
    pub title: String,
    pub alias: Option<String>,
    pub status: String,
    pub status_since: Option<String>,
    pub waiting_for: Option<String>,
    pub git_branch: Option<String>,
    pub process_id: Option<f64>,
    pub provider: Option<Provider>,
    pub entrypoint: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompactJob {
    pub id: String,
    pub name: Option<String>,
    pub state_since: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaitDisplay {
    pub reason: WaitReason,
    pub key: Option<&'static str>,
    pub tool: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactRow {
    pub id: String,
    pub title: String,
    pub status: String,
    pub detail: Option<String>,
    pub detail_key: Option<&'static str>,
    pub detail_tool: Option<String>,
    pub reason: Option<WaitReason>,
    pub elapsed: Option<String>,
    pub long: bool,
    #[serde(serialize_with = "ser_opt_num")]
    pub snoozed_until: Option<f64>,
    #[serde(serialize_with = "ser_num")]
    pub since: f64,
    pub job: bool,
    pub can_jump: bool,
    pub badge: Option<Provider>,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactView {
    pub waiting: Vec<CompactRow>,
    pub working: Vec<CompactRow>,
    pub others: Vec<CompactRow>,
    #[serde(serialize_with = "ser_num")]
    pub active_waiting: f64,
}

pub struct CompactInput<'a> {
    pub now_ms: f64,
    pub terminals: &'a [CompactTerminal],
    pub jobs: &'a [CompactJob],
    pub tool_of: &'a dyn Fn(&str) -> Option<String>,
    pub snoozed_until: &'a dyn Fn(&str) -> Option<f64>,
}

pub fn wait_display(waiting_for: Option<&str>, tool: Option<&str>) -> Option<WaitDisplay> {
    let waiting_for = waiting_for.filter(|w| !w.is_empty())?;
    let reason = wait_reason(Some(waiting_for));
    let tool = tool.filter(|t| !t.is_empty());
    Some(match reason {
        WaitReason::Permission => match tool {
            Some("ExitPlanMode") => WaitDisplay { reason, key: Some("wait.plan"), tool: None, text: None },
            Some(t) => WaitDisplay { reason, key: Some("wait.permissionTool"), tool: Some(t.to_string()), text: None },
            None => WaitDisplay { reason, key: Some("wait.permission"), tool: None, text: None },
        },
        WaitReason::Question => WaitDisplay { reason, key: Some("wait.question"), tool: None, text: None },
        WaitReason::Other => WaitDisplay { reason, key: None, tool: None, text: Some(waiting_for.to_string()) },
    })
}

pub fn duration_label(from_iso: Option<&str>, to_ms: f64) -> Option<String> {
    let from = parse_ms(from_iso?);
    if !from.is_finite() {
        return None;
    }
    let mut s = ((to_ms - from) / 1000.0).floor().max(0.0) as i64;
    let h = s / 3600;
    s -= h * 3600;
    let m = s / 60;
    s -= m * 60;
    Some(if h > 0 {
        format!("{h}h {m:02}m")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    })
}

fn since_ms(iso: Option<&str>) -> f64 {
    let v = iso.map_or(f64::NAN, parse_ms);
    if v.is_finite() {
        v
    } else {
        NO_SINCE
    }
}

fn row(x: &CompactTerminal, input: &CompactInput<'_>) -> CompactRow {
    let since = since_ms(x.status_since.as_deref());
    let waiting = x.status == "waiting";
    let tool = (input.tool_of)(&x.id);
    let wait = if waiting { wait_display(x.waiting_for.as_deref(), tool.as_deref()) } else { None };
    let (detail, detail_key, detail_tool) = match (&wait, waiting) {
        (Some(w), _) => (w.text.clone(), w.key, w.tool.clone()),
        (None, true) => (None, None, None),
        (None, false) => (x.git_branch.clone().filter(|b| !b.is_empty()), None, None),
    };
    CompactRow {
        id: x.id.clone(),
        title: x.alias.clone().filter(|a| !a.is_empty()).unwrap_or_else(|| x.title.clone()),
        status: x.status.clone(),
        detail,
        detail_key,
        detail_tool,
        reason: wait.as_ref().map(|w| w.reason).filter(|r| *r != WaitReason::Other),
        elapsed: duration_label(x.status_since.as_deref(), input.now_ms),
        long: waiting && input.now_ms - since >= LONG_WAIT_MS,
        snoozed_until: (input.snoozed_until)(&x.id),
        since,
        job: false,
        can_jump: x.process_id.is_some_and(|p| p != 0.0),
        badge: badge_of(x.provider),
        mode: x.entrypoint.clone(),
    }
}

fn job_row(j: &CompactJob, now_ms: f64) -> CompactRow {
    let since = since_ms(j.state_since.as_deref());
    CompactRow {
        id: format!("job:{}", j.id),
        title: j.name.clone().unwrap_or_else(|| j.id.clone()),
        status: "waiting".into(),
        detail: None,
        detail_key: Some("jobs.blockedReason"),
        detail_tool: None,
        reason: None,
        elapsed: duration_label(j.state_since.as_deref(), now_ms),
        long: now_ms - since >= LONG_WAIT_MS,
        snoozed_until: None,
        since,
        job: true,
        can_jump: false,
        badge: None,
        mode: None,
    }
}

fn by_age(a: &CompactRow, b: &CompactRow) -> std::cmp::Ordering {
    a.since.total_cmp(&b.since).then_with(|| locale_compare(&a.title, &b.title))
}

pub fn compact_view(input: &CompactInput<'_>) -> CompactView {
    let mut waiting: Vec<CompactRow> = input.terminals.iter().filter(|x| x.status == "waiting").map(|x| row(x, input)).collect();
    waiting.extend(input.jobs.iter().map(|j| job_row(j, input.now_ms)));
    waiting.sort_by(|a, b| a.snoozed_until.is_some().cmp(&b.snoozed_until.is_some()).then_with(|| by_age(a, b)));
    let mut working: Vec<CompactRow> = input.terminals.iter().filter(|x| x.status == "working").map(|x| row(x, input)).collect();
    working.sort_by(by_age);
    let mut others: Vec<CompactRow> = input.terminals.iter().filter(|x| x.status != "waiting" && x.status != "working").map(|x| row(x, input)).collect();
    others.sort_by(by_age);
    let active_waiting = waiting.iter().filter(|r| r.snoozed_until.is_none()).count() as f64;
    CompactView { waiting, working, others, active_waiting }
}
