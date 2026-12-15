use core_vm::derive::usage::{cache_hit_rate, change, drive_of};
use serde_json::Value;

use super::support::{arg, val, Env, Outcome};

fn field(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "cacheHitRate" => {
                let a = args.first().cloned().unwrap_or(Value::Null);
                val(cache_hit_rate(field(&a, "input"), field(&a, "cacheWrite"), field(&a, "cacheRead")))
            }
            "change" => val(change(arg(args, 0)?, arg(args, 1)?)),
            "driveOf" => val(drive_of(&arg::<String>(args, 0)?)),
            _ => Err(String::new()),
        }
    };
    matches!(f, "cacheHitRate" | "change" | "driveOf").then(run)
}
