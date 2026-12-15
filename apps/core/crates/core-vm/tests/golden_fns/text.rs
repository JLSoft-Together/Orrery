use core_vm::text::{fold, mask_log, mask_secrets};
use serde_json::Value;

use super::support::{arg, Env, Outcome};

pub fn secret_mask(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = |m: fn(&str, &str, &str) -> String| -> Result<Value, String> {
        let (t, h, p): (String, String, String) = (arg(args, 0)?, arg(args, 1)?, arg(args, 2)?);
        Ok(Value::String(m(&t, &h, &p)))
    };
    match f {
        "maskSecrets" => Some(run(mask_secrets)),
        "maskLog" => Some(run(mask_log)),
        _ => None,
    }
}

pub fn fold_call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    match f {
        "fold" => Some(arg::<String>(args, 0).map(|s| Value::String(fold(&s)))),
        _ => None,
    }
}
