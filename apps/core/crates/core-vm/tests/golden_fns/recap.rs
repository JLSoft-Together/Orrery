use core_store::extra::{DayTimeline, ResponseStats, SessionRecord, UsageBucket};
use core_vm::derive::recap::{build_recap, period_days, period_totals, RecapInput};
use serde::Deserialize;
use serde_json::Value;

use super::support::{arg, val, Env, FnTable, Outcome};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    day: String,
    span: Option<usize>,
    buckets: Vec<UsageBucket>,
    history: Vec<SessionRecord>,
    timeline: Option<DayTimeline>,
    response: Option<ResponseStats>,
    now_ms: i64,
}

pub fn call(f: &str, args: &[Value], env: &Env) -> Outcome {
    let zone = |ms: i64| env.offset_min(ms);
    let run = || -> Result<Value, String> {
        match f {
            "periodDays" => val(period_days(&arg::<String>(args, 0)?, arg(args, 1)?)),
            "periodTotals" => {
                let buckets: Vec<UsageBucket> = arg(args, 0)?;
                let days: Vec<String> = arg(args, 1)?;
                val(period_totals(&buckets, &days))
            }
            "buildRecap" => {
                let i: Input = arg(args, 0)?;
                let table = FnTable::read(args.first().and_then(|a| a.get("projectOf")));
                let project_of = |d: &str| match &table {
                    Some(t) => t.get(&[Value::from(d)]).as_str().map_or_else(|| d.to_string(), str::to_string),
                    None => d.to_string(),
                };
                val(build_recap(&RecapInput {
                    day: &i.day,
                    span: i.span.unwrap_or(1),
                    buckets: &i.buckets,
                    project_of: &project_of,
                    history: &i.history,
                    timeline: i.timeline.as_ref(),
                    response: i.response.as_ref(),
                    now_ms: i.now_ms,
                    zone: &zone,
                }))
            }
            _ => Err(String::new()),
        }
    };
    matches!(f, "periodDays" | "periodTotals" | "buildRecap").then(run)
}
