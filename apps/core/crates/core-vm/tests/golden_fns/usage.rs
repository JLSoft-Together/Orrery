use serde_json::Value;

use super::support::{Env, Outcome};

pub fn call(_f: &str, _args: &[Value], _env: &Env) -> Outcome {
    None
}
