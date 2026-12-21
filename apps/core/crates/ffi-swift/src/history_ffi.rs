use std::collections::HashMap;

use core_store::extra::{DayTimeline, ResponseStats, SessionRecord, ToolStatEntry, ToolStats, UsageBucket, UsageHeatmap};
use core_vm::derive::local::FixedZone;
use core_vm::derive::recap::{build_recap, period_days, period_totals, recap_csv, Recap, RecapInput};
use core_vm::history::heatmap::{heat_grid, heat_level};
use core_vm::history::resume::{filter_sessions, resume_state, ResumeInput, SessionRow};
use core_vm::history::tool_stats::{bar_scale, error_rate, total_calls, unused_items, ExtInventory};
use serde::{Deserialize, Serialize};

use crate::error::OrreryError;

fn bad(reason: impl ToString) -> OrreryError {
    OrreryError::Unavailable { reason: reason.to_string() }
}

fn json<T: Serialize>(v: &T) -> Result<String, OrreryError> {
    serde_json::to_string(v).map_err(bad)
}

#[uniffi::export]
pub fn history_heat_grid(heatmap_json: Option<String>) -> Result<String, OrreryError> {
    let parsed: Option<UsageHeatmap> = match heatmap_json {
        Some(text) => Some(serde_json::from_str(&text).map_err(bad)?),
        None => None,
    };
    json(&heat_grid(parsed.as_ref()))
}

#[uniffi::export]
pub fn history_heat_level(n: f64, max: f64) -> u8 {
    heat_level(n, max)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolRowOut {
    name: String,
    n: u64,
    errors: Option<u64>,
    error_rate: Option<f64>,
    bar: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolStatsOut {
    days: u64,
    total_calls: u64,
    tools: Vec<ToolRowOut>,
    skills: Vec<ToolRowOut>,
    agents: Vec<ToolRowOut>,
    mcp: Vec<ToolRowOut>,
}

fn rows(list: &[ToolStatEntry]) -> Vec<ToolRowOut> {
    let max = list.iter().map(|e| e.n).max().unwrap_or(0) as f64;
    list.iter().map(|e| ToolRowOut { name: e.name.clone(), n: e.n, errors: e.errors, error_rate: error_rate(e), bar: bar_scale(e.n as f64, max) }).collect()
}

#[uniffi::export]
pub fn history_tool_stats(stats_json: String) -> Result<String, OrreryError> {
    let s: ToolStats = serde_json::from_str(&stats_json).map_err(bad)?;
    json(&ToolStatsOut { days: s.days, total_calls: total_calls(&s.tools), tools: rows(&s.tools), skills: rows(&s.skills), agents: rows(&s.agents), mcp: rows(&s.mcp) })
}

#[uniffi::export]
pub fn history_unused_items(status_json: String, stats_json: String) -> Result<String, OrreryError> {
    let status: Option<ExtInventory> = serde_json::from_str(&status_json).map_err(bad)?;
    let stats: Option<ToolStats> = serde_json::from_str(&stats_json).map_err(bad)?;
    let mut items = unused_items(status.as_ref(), stats.as_ref());
    let mut seen = std::collections::HashSet::new();
    items.retain(|i| seen.insert(serde_json::to_string(i).unwrap_or_default()));
    json(&items)
}

#[uniffi::export]
pub fn history_resume_state(input_json: String) -> Result<String, OrreryError> {
    let input: ResumeInput = serde_json::from_str(&input_json).map_err(bad)?;
    json(&resume_state(&input))
}

#[uniffi::export]
pub fn history_filter_sessions(rows_json: String, query: String) -> Result<Vec<u32>, OrreryError> {
    let list: Vec<SessionRow> = serde_json::from_str(&rows_json).map_err(bad)?;
    let hits = filter_sessions(&list, &query);
    Ok(hits.iter().filter_map(|h| list.iter().position(|r| std::ptr::eq(r, *h))).map(|i| i as u32).collect())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecapIn {
    day: String,
    span: usize,
    buckets: Vec<UsageBucket>,
    #[serde(default)]
    project_names: HashMap<String, String>,
    #[serde(default)]
    history: Vec<SessionRecord>,
    #[serde(default)]
    timeline: Option<DayTimeline>,
    #[serde(default)]
    response: Option<ResponseStats>,
    now_ms: i64,
    #[serde(default)]
    tz_offset_min: i32,
}

fn recap_of(input: &RecapIn) -> Recap {
    let names = &input.project_names;
    let project_of = |dir: &str| names.get(dir).cloned().unwrap_or_else(|| dir.to_string());
    let zone = FixedZone(input.tz_offset_min);
    build_recap(&RecapInput {
        day: &input.day,
        span: input.span,
        buckets: &input.buckets,
        project_of: &project_of,
        history: &input.history,
        timeline: input.timeline.as_ref(),
        response: input.response.as_ref(),
        now_ms: input.now_ms,
        zone: &zone,
    })
}

#[derive(Serialize)]
struct RecapOut<'a> {
    recap: &'a Recap,
    previous: Option<core_vm::derive::recap::PeriodTotals>,
}

#[uniffi::export]
pub fn recap_build(input_json: String) -> Result<String, OrreryError> {
    let input: RecapIn = serde_json::from_str(&input_json).map_err(bad)?;
    let recap = recap_of(&input);
    let span = input.span.max(1);
    let before = period_days(&input.day, span * 2);
    let previous = Some(period_totals(&input.buckets, &before[..span])).filter(|p| p.tokens > 0 || p.cost > 0.0);
    json(&RecapOut { recap: &recap, previous })
}

#[uniffi::export]
pub fn recap_csv_text(input_json: String) -> Result<String, OrreryError> {
    let input: RecapIn = serde_json::from_str(&input_json).map_err(bad)?;
    Ok(recap_csv(&recap_of(&input)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUCKET: &str = r#"{"key":"k1","day":"2026-12-16","model":"claude-opus-4-5","project":"/w/app","messages":3,"input":1000,"output":500,"cacheWrite5m":0,"cacheWrite1h":0,"cacheRead":2000}"#;

    #[test]
    fn heat_grid_places_hours_by_weekday() {
        let out = history_heat_grid(Some(r#"{"days":[{"day":"2026-12-16","hours":[0,0,0,0,0,0,0,0,0,4]}]}"#.into())).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["total"], 4.0);
        assert_eq!(v["peak"]["hour"], 9);
        assert_eq!(history_heat_level(4.0, 4.0), 4);
        assert!(history_heat_grid(Some("{".into())).is_err());
    }

    #[test]
    fn tool_stats_report_rates_and_total() {
        let json = r#"{"days":7,"project":null,"projects":[],"tools":[{"name":"Bash","n":10,"errors":2},{"name":"Read","n":5}],"skills":[],"agents":[],"mcp":[],"used30":{"skills":[],"mcp":[]}}"#;
        let v: serde_json::Value = serde_json::from_str(&history_tool_stats(json.into()).unwrap()).unwrap();
        assert_eq!(v["totalCalls"], 15);
        assert_eq!(v["tools"][0]["errorRate"], 0.2);
        assert!(v["tools"][1]["errorRate"].is_null());
    }

    #[test]
    fn unused_items_skip_used_names_and_need_both_inputs() {
        let stats = r#"{"days":30,"project":null,"projects":[],"tools":[],"skills":[],"agents":[],"mcp":[],"used30":{"skills":["alpha"],"mcp":["my server"]}}"#;
        let status = r#"{"configured":[{"name":"my server","scopes":["user"]},{"name":"idle","scopes":["project"]}],"skills":{"user":["alpha","beta"],"project":[]}}"#;
        let v: serde_json::Value = serde_json::from_str(&history_unused_items(status.into(), stats.into()).unwrap()).unwrap();
        assert_eq!(v, serde_json::json!([{"kind":"mcp","name":"idle","scope":"project"},{"kind":"skill","name":"beta","scope":"user"}]));
        assert_eq!(history_unused_items("null".into(), stats.into()).unwrap(), "[]");
        assert!(history_unused_items("{".into(), stats.into()).is_err());
    }

    #[test]
    fn unused_items_dedupe_same_name_and_scope_keep_different_scopes() {
        let stats = r#"{"days":30,"project":null,"projects":[],"tools":[],"skills":[],"agents":[],"mcp":[],"used30":{"skills":[],"mcp":[]}}"#;
        let status = r#"{"configured":[{"name":"dup","scopes":["user"]},{"name":"dup","scopes":["user"]},{"name":"dup","scopes":["project"]}],"skills":{"user":[],"project":[]}}"#;
        let v: serde_json::Value = serde_json::from_str(&history_unused_items(status.into(), stats.into()).unwrap()).unwrap();
        assert_eq!(v, serde_json::json!([{"kind":"mcp","name":"dup","scope":"user"},{"kind":"mcp","name":"dup","scope":"project"}]));
    }

    #[test]
    fn resume_blocks_without_an_agent_session_id() {
        let v: serde_json::Value = serde_json::from_str(&history_resume_state(r#"{"hasTerminals":true,"sessionId":"x","cwd":"/w"}"#.into()).unwrap()).unwrap();
        assert_eq!(v["reason"], "noId");
    }

    #[test]
    fn search_folds_vietnamese_marks() {
        let rows = r#"[{"title":"Sửa lỗi đăng nhập"},{"title":"Other"}]"#;
        assert_eq!(history_filter_sessions(rows.into(), "sua loi".into()).unwrap(), vec![0]);
        assert_eq!(history_filter_sessions(rows.into(), "".into()).unwrap(), vec![0, 1]);
    }

    #[test]
    fn recap_sums_period_and_csv_has_header_only_without_sessions() {
        let input = format!(r#"{{"day":"2026-12-16","span":1,"buckets":[{BUCKET}],"projectNames":{{"/w/app":"app"}},"nowMs":1796860800000}}"#);
        let v: serde_json::Value = serde_json::from_str(&recap_build(input.clone()).unwrap()).unwrap();
        assert_eq!(v["recap"]["tokens"]["input"], 1000);
        assert_eq!(v["recap"]["projects"][0]["id"], "app");
        assert!(v["previous"].is_null());
        assert!(recap_csv_text(input).unwrap().starts_with("title,cwd,branch"));
    }
}
