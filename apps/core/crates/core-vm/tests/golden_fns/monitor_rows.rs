use std::collections::HashMap;

use core_store::Agent;
use core_vm::derive::groups::{ended_today, frozen_sort, longest_command, monitor_groups, running_commands, CommandRow, SessionLike, TermRef};
use serde::Deserialize;
use serde_json::Value;

use super::rows::{rows, Row};
use super::support::{arg, val, Env, Outcome};

#[derive(Deserialize)]
struct Term {
    status: core_store::model::TerminalStatus,
    provider: Option<core_store::model::Provider>,
}

pub fn call(f: &str, args: &[Value], env: &Env) -> Outcome {
    let zone = |ms: i64| env.offset_min(ms);
    let run = || -> Result<Value, String> {
        match f {
            "monitorGroups" => {
                let list = rows(args, 0)?;
                let refs: Vec<&Row> = list.iter().collect();
                val(monitor_groups(&refs, arg(args, 1)?, &zone))
            }
            "endedToday" => {
                let row = Row(args.first().cloned().unwrap_or(Value::Null));
                val(ended_today(&row, arg(args, 1)?, &zone))
            }
            "frozenSort" => {
                let list = rows(args, 0)?;
                let order: Vec<String> = arg(args, 1)?;
                Ok(Value::Array(frozen_sort(&list, &order, |r: &Row| r.id()).into_iter().map(|r| r.0.clone()).collect()))
            }
            "runningCommands" => {
                let agents: Vec<Agent> = arg(args, 0)?;
                let terms: HashMap<String, Term> = arg(args, 1)?;
                let refs: Vec<&Agent> = agents.iter().collect();
                val(running_commands(&refs, |id| terms.get(id).map(|t| TermRef { status: t.status, provider: t.provider })))
            }
            "longestCommand" => {
                let list: Vec<CommandRow> = arg(args, 0)?;
                val(longest_command(&list))
            }
            _ => Err(String::new()),
        }
    };
    matches!(f, "monitorGroups" | "endedToday" | "frozenSort" | "runningCommands" | "longestCommand").then(run)
}
