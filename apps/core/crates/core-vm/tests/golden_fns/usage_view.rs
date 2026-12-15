use core_store::extra::{Dict, UsageBucket};
use core_vm::derive::usage::{UsageQuery, UsageView};
use serde::Deserialize;
use serde_json::Value;

use super::support::{arg, val, Env, Outcome};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    buckets: Vec<UsageBucket>,
    #[serde(default)]
    roots: Dict<String>,
    today: String,
    range: Option<Value>,
    metric: Option<Value>,
    hidden: Option<Value>,
    project: Option<String>,
    model: Option<String>,
    select_day: Option<String>,
    group_repos: Option<bool>,
    origin: Option<Value>,
}

fn set<T: serde::de::DeserializeOwned>(slot: &mut T, v: Option<Value>) -> Result<(), String> {
    if let Some(v) = v {
        *slot = serde_json::from_value(v).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    if f != "usageView" {
        return None;
    }
    let run = || -> Result<Value, String> {
        let input: Input = arg(args, 0)?;
        let mut q = UsageQuery { today: input.today, project: input.project, model: input.model, selected_day: input.select_day, ..UsageQuery::default() };
        set(&mut q.range, input.range)?;
        set(&mut q.metric, input.metric)?;
        set(&mut q.hidden, input.hidden)?;
        set(&mut q.origin, input.origin)?;
        if let Some(g) = input.group_repos {
            q.group_repos = g;
        }
        val(UsageView::compute(&input.buckets, &input.roots, &q))
    };
    Some(run())
}
