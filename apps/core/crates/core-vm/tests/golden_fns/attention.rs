use core_store::Agent;
use core_vm::derive::attention::cache_state;
use core_vm::derive::groups::SessionLike;
use serde_json::Value;

use super::rows::Row;
use super::support::{arg, opt_arg, val, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    if f != "cacheState" {
        return None;
    }
    let run = || -> Result<Value, String> {
        let agent: Option<Agent> = opt_arg(args, 0)?;
        let term = Row(args.get(1).cloned().unwrap_or(Value::Null));
        val(cache_state(agent.as_ref(), term.status(), arg(args, 2)?))
    };
    Some(run())
}
