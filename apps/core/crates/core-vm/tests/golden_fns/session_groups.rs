use core_vm::derive::groups::{group_sessions, same_session_groups, SessionGroup};
use serde_json::Value;

use super::rows::{rows, Row};
use super::support::{arg, opt_arg, val, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "groupSessions" => {
                let list = rows(args, 0)?;
                let refs: Vec<&Row> = list.iter().collect();
                val(group_sessions(&refs))
            }
            "sameSessionGroups" => {
                let a: Option<Vec<SessionGroup>> = opt_arg(args, 0)?;
                let b: Vec<SessionGroup> = arg(args, 1)?;
                val(same_session_groups(a.as_deref(), &b))
            }
            _ => Err(String::new()),
        }
    };
    matches!(f, "groupSessions" | "sameSessionGroups").then(run)
}
