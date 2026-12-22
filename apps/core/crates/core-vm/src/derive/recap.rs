use std::collections::{HashMap, HashSet};

pub use core_store::extra::{BackgroundJob, JobState, UsageBucket};
use core_store::extra::{DayTimeline, LaneStatus, ResponseStats, SessionRecord};
use serde::{Deserialize, Serialize};

use crate::derive::header::js_round;
use crate::derive::local::{local_day_of, shift_day, Zone};
use crate::derive::pricing::bucket_cost;
use crate::entities::parse_ms;

pub const RECAP_TOP: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecapRow {
    pub id: String,
    pub tokens: u64,
    pub cost: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecapDay {
    pub day: String,
    pub tokens: u64,
    pub cost: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecapTokens {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub messages: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct LaneTime {
    pub working: f64,
    pub waiting: f64,
    pub idle: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recap {
    pub day: String,
    pub days: Vec<String>,
    pub per_day: Vec<RecapDay>,
    pub tokens: RecapTokens,
    pub cost: f64,
    pub models: Vec<RecapRow>,
    pub projects: Vec<RecapRow>,
    pub ended: Vec<SessionRecord>,
    pub time: Option<LaneTime>,
    pub sessions_seen: Option<usize>,
    pub response: Option<ResponseStats>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct PeriodTotals {
    pub cost: f64,
    pub tokens: u64,
}

pub struct RecapInput<'a> {
    pub day: &'a str,
    pub span: usize,
    pub buckets: &'a [UsageBucket],
    pub project_of: &'a dyn Fn(&str) -> String,
    pub history: &'a [SessionRecord],
    pub timeline: Option<&'a DayTimeline>,
    pub response: Option<&'a ResponseStats>,
    pub now_ms: i64,
    pub zone: &'a dyn Zone,
}

fn bucket_tokens(b: &UsageBucket) -> u64 {
    b.input + b.output + b.cache_write5m + b.cache_write1h
}

pub fn period_days(end: &str, span: usize) -> Vec<String> {
    (0..span).rev().map(|i| shift_day(end, -(i as i64))).collect()
}

pub fn period_totals(buckets: &[UsageBucket], days: &[String]) -> PeriodTotals {
    let set: HashSet<&str> = days.iter().map(String::as_str).collect();
    let mut out = PeriodTotals::default();
    for b in buckets.iter().filter(|b| set.contains(b.day.as_str())) {
        out.cost += bucket_cost(b).unwrap_or(0.0);
        out.tokens += bucket_tokens(b);
    }
    out
}

#[derive(Default)]
struct Rows {
    order: Vec<String>,
    map: HashMap<String, RecapRow>,
}

impl Rows {
    fn add(&mut self, id: &str, tokens: u64, cost: f64) {
        let row = self.map.entry(id.to_string()).or_insert_with(|| {
            self.order.push(id.to_string());
            RecapRow { id: id.to_string(), tokens: 0, cost: 0.0 }
        });
        row.tokens += tokens;
        row.cost += cost;
    }

    fn top(mut self, n: usize) -> Vec<RecapRow> {
        let mut rows: Vec<RecapRow> = self.order.iter().filter_map(|id| self.map.remove(id)).collect();
        rows.sort_by(|a, b| b.cost.partial_cmp(&a.cost).unwrap_or(std::cmp::Ordering::Equal).then_with(|| b.tokens.cmp(&a.tokens)));
        rows.truncate(n);
        rows
    }
}

pub fn build_recap(input: &RecapInput<'_>) -> Recap {
    let mut tokens = RecapTokens::default();
    let mut models = Rows::default();
    let mut projects = Rows::default();
    let days = period_days(input.day, input.span.max(1));
    let day_set: HashSet<&str> = days.iter().map(String::as_str).collect();
    let mut per_day: Vec<RecapDay> = days.iter().map(|d| RecapDay { day: d.clone(), tokens: 0, cost: 0.0 }).collect();
    let mut cost = 0.0;
    for b in input.buckets {
        if !day_set.contains(b.day.as_str()) {
            continue;
        }
        let c = bucket_cost(b).unwrap_or(0.0);
        let tk = bucket_tokens(b);
        if let Some(pd) = per_day.iter_mut().find(|p| p.day == b.day) {
            pd.tokens += tk;
            pd.cost += c;
        }
        tokens.input += b.input;
        tokens.output += b.output;
        tokens.cache_write += b.cache_write5m + b.cache_write1h;
        tokens.cache_read += b.cache_read;
        tokens.messages += b.messages;
        cost += c;
        models.add(&b.model, tk, c);
        projects.add(&(input.project_of)(&b.project), tk, c);
    }
    let daily = days.len() == 1;
    let tl = input.timeline.filter(|t| daily && t.day == input.day);
    let time = tl.map(|tl| {
        let mut time = LaneTime::default();
        for lane in &tl.lanes {
            for s in &lane.segments {
                let to = s.to.as_deref().map_or(input.now_ms as f64, parse_ms);
                let ms = (to - parse_ms(&s.from)).max(0.0);
                match s.status {
                    LaneStatus::Working => time.working += ms,
                    LaneStatus::Waiting => time.waiting += ms,
                    LaneStatus::Idle => time.idle += ms,
                }
            }
        }
        time
    });
    let ended = input.history.iter().filter(|r| local_day_of(&r.ended_at, input.zone).is_some_and(|d| day_set.contains(d.as_str()))).cloned().collect();
    Recap {
        day: input.day.to_string(),
        days: days.clone(),
        per_day,
        tokens,
        cost,
        models: models.top(RECAP_TOP),
        projects: projects.top(RECAP_TOP),
        ended,
        time,
        sessions_seen: tl.map(|t| t.lanes.len()),
        response: input.response.filter(|r| daily && r.day == input.day).cloned(),
    }
}

fn csv_cell(v: Option<String>) -> String {
    let s = v.unwrap_or_default();
    if s.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

fn safe(s: Option<&str>) -> Option<String> {
    s.map(|s| if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{s}") } else { s.to_string() })
}

fn js_num(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e21 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

const CSV_HEAD: &str = "title,cwd,branch,model,started,ended,input_tokens,output_tokens,cache_read_tokens,subagents,compactions,cost_usd,working_min,waiting_min";

pub fn recap_csv(recap: &Recap) -> String {
    let min = |ms: Option<f64>| ms.map(|m| js_num(js_round(m / 60_000.0)));
    let mut lines = vec![CSV_HEAD.to_string()];
    for r in &recap.ended {
        let cells = [
            safe(Some(&r.title)),
            safe(r.cwd.as_deref()),
            safe(r.git_branch.as_deref()),
            safe(r.model.as_deref()),
            safe(r.started_at.as_deref()),
            safe(Some(&r.ended_at)),
            Some(r.input_tokens.to_string()),
            Some(r.output_tokens.to_string()),
            Some(r.cache_read_tokens.to_string()),
            Some(r.subagents.to_string()),
            r.compactions.map(|c| c.to_string()),
            r.cost_usd.map(|c| format!("{:.4}", c.0)),
            min(r.working_ms.map(|m| m.0)),
            min(r.waiting_ms.map(|m| m.0)),
        ];
        lines.push(cells.into_iter().map(csv_cell).collect::<Vec<_>>().join(","));
    }
    lines.join("\r\n")
}
