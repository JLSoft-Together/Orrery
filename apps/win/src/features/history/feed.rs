use super::model::{HistoryData, SessionRow, ToolStat};
use crate::vm::heatmap::HeatGrid;
use crate::vm::history_feed::HistoryFeed;
use crate::vm::status::Status;
use crate::vm::tree::project_name;
use core_vm::history::heatmap::heat_grid;
use core_vm::history::resume::{ResumeInput, ResumeReason, resume_state};
use jiff::Timestamp;
use serde_json::Value;
use std::collections::HashSet;

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn secs(s: Option<String>) -> Option<i64> {
    s.and_then(|v| v.parse::<Timestamp>().ok()).map(|t| t.as_second())
}

pub fn provider_of(recorded: Option<&str>, model: Option<&str>) -> Option<&'static str> {
    match recorded {
        Some("claude") => return Some("claude"),
        Some("codex") => return Some("codex"),
        Some(_) => return None,
        None => {}
    }
    let name = model?.trim().to_lowercase();
    if name.starts_with("claude") || ["opus", "sonnet", "haiku", "fable"].iter().any(|m| name.contains(m)) {
        Some("claude")
    } else if ["gpt", "o3", "o4", "codex"].iter().any(|m| name.starts_with(m)) {
        Some("codex")
    } else {
        None
    }
}

fn row(v: &Value) -> Option<SessionRow> {
    let id = text(v, "id")?;
    let title = text(v, "title").unwrap_or_default();
    let cwd = text(v, "cwd");
    let project = cwd.as_deref().map(project_name).unwrap_or_default();
    let started = secs(text(v, "startedAt"));
    let ended = secs(text(v, "endedAt"));
    Some(SessionRow {
        folded: crate::vm::fold::fold(&format!("{title} {project}")),
        title,
        project,
        status: Status::Done,
        minutes: started.zip(ended).map(|(s, e)| (e - s).max(0) / 60),
        started: started.or(ended),
        live: false,
        session_id: text(v, "sessionId"),
        cwd,
        provider: provider_of(text(v, "provider").as_deref(), text(v, "model").as_deref()),
        in_state: false,
        id,
    })
}

fn tools_of(v: &Value) -> Vec<ToolStat> {
    let mut out: Vec<ToolStat> = v
        .get("tools")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let calls = t.get("n").and_then(Value::as_u64)? as usize;
            Some(ToolStat { tool: text(t, "name")?, calls, errors: t.get("errors").and_then(Value::as_u64).map(|e| e as usize) })
        })
        .collect();
    out.sort_by(|a, b| b.calls.cmp(&a.calls).then_with(|| a.tool.cmp(&b.tool)));
    out
}

fn heat_of(v: &Value) -> Option<HeatGrid> {
    let parsed = serde_json::from_value(v.clone()).ok();
    parsed.as_ref()?;
    let core = heat_grid(parsed.as_ref());
    let mut out = HeatGrid::default();
    for (to, from) in out.rows.iter_mut().zip(core.rows.iter()) {
        for (slot, n) in to.iter_mut().zip(from.iter()) {
            *slot = n.round() as u64;
        }
    }
    out.max = core.max.round() as u64;
    out.total = core.total.round() as u64;
    out.peak = core.peak.map(|p| (p.weekday, p.hour));
    Some(out)
}

pub fn merge(data: &mut HistoryData, feed: &HistoryFeed) {
    if let Some(records) = &feed.sessions {
        let known: HashSet<String> = data.all.iter().map(|r| r.id.clone()).collect();
        data.all.extend(records.iter().filter_map(row).filter(|r| !known.contains(&r.id)));
    }
    if let Some(heat) = feed.heatmap.as_ref().and_then(heat_of) {
        data.heat = heat;
        data.core_heat = true;
    }
    if let Some(v) = feed.tool_stats.as_ref().filter(|v| v.get("tools").is_some_and(Value::is_array)) {
        data.tools = tools_of(v);
        data.total_calls = data.tools.iter().map(|t| t.calls).sum();
        data.core_tools = true;
    }
}

pub fn resume_reason(session_id: &str, cwd: Option<&str>, running: bool) -> Option<&'static str> {
    let input = ResumeInput { has_terminals: true, session_id: Some(session_id.to_owned()), cwd: cwd.map(str::to_owned), running_elsewhere: running, has_open_pane: false, pane_key: None };
    resume_state(&input).reason.map(|r| match r {
        ResumeReason::NoTerminals => "x2.resume.noTerminals",
        ResumeReason::NoId => "x2.resume.noId",
        ResumeReason::NoFolder => "x2.resume.noFolder",
        ResumeReason::Running => "x2.resume.running",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SID: &str = "11111111-2222-3333-4444-555555555555";

    #[test]
    fn ended_records_join_the_rows_once_and_core_stats_replace_local_ones() {
        let mut d = HistoryData::default();
        d.all.push(SessionRow { id: "a".into(), ..row(&json!({"id": "a"})).unwrap() });
        let feed = HistoryFeed {
            sessions: Some(vec![
                json!({"id": "a", "title": "dup"}),
                json!({"id": "old", "title": "Done work", "cwd": "/w/app", "sessionId": SID, "model": "claude-opus-5", "startedAt": "2026-12-20T09:00:00Z", "endedAt": "2026-12-20T09:30:00Z"}),
                json!({"title": "no id"}),
            ]),
            heatmap: Some(json!({"days": [{"day": "2026-12-16", "hours": [0,0,0,0,0,0,0,0,0,4]}]})),
            tool_stats: Some(json!({"days": 30, "tools": [{"name": "Read", "n": 5}, {"name": "Bash", "n": 10, "errors": 2}]})),
            ..Default::default()
        };
        merge(&mut d, &feed);
        assert_eq!(d.all.len(), 2);
        let old = &d.all[1];
        assert_eq!((old.project.as_str(), old.minutes, old.provider, old.live), ("app", Some(30), Some("claude"), false));
        assert_eq!((d.heat.total, d.heat.max, d.core_heat), (4, 4, true));
        assert_eq!(d.tools[0], ToolStat { tool: "Bash".into(), calls: 10, errors: Some(2) });
        assert_eq!((d.tools[1].errors, d.total_calls, d.core_tools), (None, 15, true));
    }

    #[test]
    fn broken_feed_data_keeps_the_local_numbers() {
        let mut d = HistoryData { total_calls: 3, ..Default::default() };
        merge(&mut d, &HistoryFeed { heatmap: Some(json!("x")), tool_stats: Some(json!(null)), ..Default::default() });
        assert_eq!((d.total_calls, d.core_heat, d.core_tools), (3, false, false));
    }

    #[test]
    fn provider_and_resume_rules_follow_mac() {
        assert_eq!(provider_of(Some("codex"), Some("opus")), Some("codex"));
        assert_eq!(provider_of(Some("other"), Some("opus")), None);
        assert_eq!(provider_of(None, Some("gpt-5")), Some("codex"));
        assert_eq!(provider_of(None, None), None);
        assert_eq!(resume_reason(SID, Some("/w"), false), None);
        assert_eq!(resume_reason("x", Some("/w"), false), Some("x2.resume.noId"));
        assert_eq!(resume_reason(SID, None, false), Some("x2.resume.noFolder"));
        assert_eq!(resume_reason(SID, Some("/w"), true), Some("x2.resume.running"));
    }
}
