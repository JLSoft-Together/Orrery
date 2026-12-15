use std::collections::HashSet;

use core_vm::derive::groups::{sort_sessions, SessionSort};
use serde_json::Value;

use super::rows::rows;
use super::support::{arg, opt_arg, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    if f != "sortSessions" {
        return None;
    }
    let run = || -> Result<Value, String> {
        let list = rows(args, 0)?;
        let by: SessionSort = arg(args, 1)?;
        let pinned: HashSet<String> = opt_arg(args, 2)?.unwrap_or_default();
        Ok(Value::Array(sort_sessions(&list, by, &pinned).into_iter().map(|r| r.0.clone()).collect()))
    };
    Some(run())
}
