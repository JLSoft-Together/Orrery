use super::text::esc;
use super::text_board::{dur, tb};
use serde_json::Value;

pub const BRIEF_HOURS: [i64; 4] = [0, 1, 2, 4];
pub const BRIEF_LINES_MAX: usize = 8;
pub const NIGHT_DEFAULT_MS: i64 = 12 * 3_600_000;
pub const NIGHT_MAX_MS: i64 = 24 * 3_600_000;
pub const MORNING_FROM: i64 = 5 * 60;
pub const MORNING_TO: i64 = 12 * 60;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ended {
    pub sessions: i64,
    pub total: i64,
    pub working_ms: Option<f64>,
    pub waiting_ms: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BriefRow {
    pub project: String,
    pub label: String,
    pub ended: Ended,
    pub working: Option<i64>,
    pub waiting: Option<i64>,
}

pub fn default_brief() -> Value {
    serde_json::json!({"morning": false, "hours": 0})
}

pub fn read_brief(v: &Value) -> Value {
    let morning = v.get("morning").and_then(Value::as_bool);
    let hours = v.get("hours").and_then(Value::as_i64).filter(|h| BRIEF_HOURS.contains(h) && v["hours"].as_f64() == Some(*h as f64));
    match (morning, hours) {
        (Some(m), Some(h)) => serde_json::json!({"morning": m, "hours": h}),
        _ => default_brief(),
    }
}

pub fn night_since(mark: Option<i64>, now: i64) -> i64 {
    match mark {
        Some(m) if m < now => m.max(now - NIGHT_MAX_MS),
        _ => now - NIGHT_DEFAULT_MS,
    }
}

fn owner_of<'a>(projects: &'a [String], cwd: &str) -> Option<&'a String> {
    projects.iter().filter(|p| crate::util::is_inside_or_same(p, cwd)).max_by_key(|p| p.chars().count())
}

pub fn ended_by_project(history: &Value, projects: &[String], since: i64, until: i64) -> Vec<(String, Ended)> {
    let mut out: Vec<(String, Ended)> = projects.iter().map(|p| (p.clone(), Ended::default())).collect();
    let Some(list) = history.as_array() else { return out };
    for r in list {
        let Some(cwd) = r["cwd"].as_str().filter(|c| !c.is_empty()) else { continue };
        let Some(project) = owner_of(projects, cwd) else { continue };
        let Some((_, e)) = out.iter_mut().find(|(p, _)| p == project) else { continue };
        e.total += 1;
        let Some(at) = r["endedAt"].as_str().and_then(core_transcript::time::parse_iso) else { continue };
        if at < since || at > until {
            continue;
        }
        e.sessions += 1;
        let ms = |k: &str| r[k].as_f64().filter(|n| n.is_finite() && *n >= 0.0);
        if let Some(w) = ms("workingMs") {
            e.working_ms = Some(e.working_ms.unwrap_or(0.0) + w);
        }
        if let Some(w) = ms("waitingMs") {
            e.waiting_ms = Some(e.waiting_ms.unwrap_or(0.0) + w);
        }
    }
    out
}

pub fn pane_counts(panes: &[Value]) -> (i64, i64) {
    let n = |s: &str| panes.iter().filter(|p| p["status"] == s).count() as i64;
    (n("working"), n("waiting"))
}

pub fn active(r: &BriefRow) -> bool {
    r.ended.sessions > 0 || r.working.unwrap_or(0) > 0 || r.waiting.unwrap_or(0) > 0
}

pub fn row_line(vi: bool, r: &BriefRow) -> String {
    let icon = if r.waiting.unwrap_or(0) > 0 {
        "🟡"
    } else if r.working.unwrap_or(0) > 0 {
        "🟢"
    } else {
        "⚪"
    };
    let mut parts: Vec<String> = Vec::new();
    if r.ended.sessions > 0 {
        let mut s = format!("{} session", r.ended.sessions);
        if let Some(w) = r.ended.working_ms.filter(|w| *w > 0.0) {
            s.push_str(&format!(", {} {}", tb(vi, "ran"), dur(vi, w)));
        }
        if let Some(w) = r.ended.waiting_ms.filter(|w| *w > 0.0) {
            s.push_str(&format!(", {} {}", tb(vi, "waited"), dur(vi, w)));
        }
        parts.push(s);
    }
    let mut live: Vec<String> = Vec::new();
    if let Some(n) = r.working.filter(|n| *n > 0) {
        live.push(format!("{n} {}", tb(vi, "paneWorking")));
    }
    if let Some(n) = r.waiting.filter(|n| *n > 0) {
        live.push(format!("{n} {}", tb(vi, "paneWaiting")));
    }
    if !live.is_empty() {
        parts.push(live.join(", "));
    }
    format!("{icon} <b>{}</b>: {}", esc(&r.label), parts.join("; "))
}

pub fn brief_html(vi: bool, head: &str, rows: &[BriefRow]) -> String {
    let shown: Vec<&BriefRow> = rows.iter().filter(|r| active(r)).collect();
    if shown.is_empty() {
        return format!("{head}\n{}", tb(vi, "briefEmpty"));
    }
    let room = BRIEF_LINES_MAX - 1;
    let mut lines = vec![head.to_string()];
    let (fit, rest) = if shown.len() > room { (room - 1, shown.len() - (room - 1)) } else { (shown.len(), 0) };
    lines.extend(shown.iter().take(fit).map(|r| row_line(vi, r)));
    if rest > 0 {
        lines.push(super::text_board::more_projects(vi, rest));
    }
    lines.join("\n")
}

pub fn signature(rows: &[BriefRow]) -> String {
    let mut parts: Vec<String> = rows.iter().map(|r| format!("{}|{}|{}|{}", r.project, r.ended.total, r.working.map(|n| n.to_string()).unwrap_or_default(), r.waiting.map(|n| n.to_string()).unwrap_or_default())).collect();
    parts.sort();
    parts.join("\n")
}

pub fn hourly_due(hours: i64, last_at: Option<i64>, now: i64, quiet: bool) -> bool {
    hours > 0 && !quiet && last_at.is_none_or(|at| now - at >= hours * 3_600_000)
}

pub fn morning_due(on: bool, minute: i64, day: &str, sent_day: Option<&str>, quiet: bool) -> bool {
    on && !quiet && (MORNING_FROM..MORNING_TO).contains(&minute) && sent_day != Some(day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(label: &str, sessions: i64, working: Option<i64>, waiting: Option<i64>) -> BriefRow {
        BriefRow { project: format!("/p/{label}"), label: label.into(), ended: Ended { sessions, total: sessions, ..Ended::default() }, working, waiting }
    }

    #[test]
    fn counts_ended_sessions_per_longest_project() {
        let h = json!([
            {"cwd": "/p/app", "endedAt": "2026-12-15T01:00:00.000Z", "workingMs": 600000, "waitingMs": 60000},
            {"cwd": "/p/app/sub", "endedAt": "2026-12-15T02:00:00.000Z", "workingMs": 1200000},
            {"cwd": "/p/app/sub", "endedAt": "2026-12-15T03:00:00.000Z"},
            {"cwd": "/p/app", "endedAt": "2026-12-14T01:00:00.000Z", "workingMs": 999999999},
            {"cwd": "/other", "endedAt": "2026-12-15T01:00:00.000Z"},
            {"cwd": "/p/app", "endedAt": "soon"}
        ]);
        let since = core_transcript::time::parse_iso("2026-12-15T00:00:00Z").unwrap();
        let until = since + 6 * 3_600_000;
        let projects = vec!["/p/app".to_string(), "/p/app/sub".to_string()];
        let got = ended_by_project(&h, &projects, since, until);
        assert_eq!(got[0].1, Ended { sessions: 1, total: 3, working_ms: Some(600000.0), waiting_ms: Some(60000.0) });
        assert_eq!(got[1].1, Ended { sessions: 2, total: 2, working_ms: Some(1200000.0), waiting_ms: None });
        assert_eq!(ended_by_project(&json!(null), &projects, since, until)[0].1, Ended::default());
    }

    #[test]
    fn html_keeps_eight_lines_and_skips_idle_projects() {
        let mut rows: Vec<BriefRow> = (0..10).map(|i| row(&format!("p{i}"), 1, Some(1), Some(0))).collect();
        rows.push(row("idle", 0, Some(0), Some(0)));
        let html = brief_html(true, "🌙 head", &rows);
        let lines: Vec<&str> = html.lines().collect();
        assert_eq!(lines.len(), 8);
        assert!(lines[7].contains('4'));
        assert!(!html.contains("idle"));
        assert_eq!(brief_html(false, "h", &[row("x", 0, None, None)]), "h\nNo activity in this window.");
    }

    #[test]
    fn line_shows_only_known_numbers() {
        let mut r = row("A<b>", 2, Some(1), Some(2));
        r.ended.working_ms = Some(130.0 * 60_000.0);
        assert_eq!(row_line(false, &r), "🟡 <b>A&lt;b&gt;</b>: 2 session, ran 2h10; 1 pane working, 2 waiting for you");
        let r = row("B", 0, Some(3), None);
        assert_eq!(row_line(true, &r), "🟢 <b>B</b>: 3 pane đang làm");
    }

    #[test]
    fn hourly_sends_only_on_change_and_after_the_interval() {
        let a = vec![row("a", 0, Some(1), Some(0))];
        let mut b = a.clone();
        b[0].ended.sessions = 5;
        assert_eq!(signature(&a), signature(&b));
        b[0].waiting = Some(1);
        assert_ne!(signature(&a), signature(&b));
        assert!(hourly_due(1, None, 0, false));
        assert!(!hourly_due(1, Some(0), 3_599_999, false));
        assert!(hourly_due(1, Some(0), 3_600_000, false));
        assert!(!hourly_due(2, Some(0), 3_600_000, false));
        assert!(!hourly_due(1, Some(0), 9_000_000, true));
        assert!(!hourly_due(0, None, 0, false));
    }

    #[test]
    fn morning_and_window_rules() {
        assert!(morning_due(true, 7 * 60, "2026-12-15", Some("2026-12-14"), false));
        assert!(!morning_due(true, 7 * 60, "2026-12-15", Some("2026-12-15"), false));
        assert!(!morning_due(true, 13 * 60, "2026-12-15", None, false));
        assert!(!morning_due(true, 7 * 60, "2026-12-15", None, true));
        assert!(!morning_due(false, 7 * 60, "2026-12-15", None, false));
        assert_eq!(night_since(None, NIGHT_MAX_MS), NIGHT_MAX_MS - NIGHT_DEFAULT_MS);
        assert_eq!(night_since(Some(5), NIGHT_MAX_MS * 3), NIGHT_MAX_MS * 2);
        assert_eq!(night_since(Some(100), 200), 100);
        assert_eq!(read_brief(&json!({"morning": true, "hours": 2})), json!({"morning": true, "hours": 2}));
        assert_eq!(read_brief(&json!({"morning": true, "hours": 3})), default_brief());
    }
}
