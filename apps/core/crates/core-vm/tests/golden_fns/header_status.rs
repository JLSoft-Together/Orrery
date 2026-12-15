use core_store::extra::PlanLimits;
use core_store::model::Provider;
use core_vm::derive::header::{limit_risk, limits_stale, worst_limit};
use serde_json::Value;

use super::support::{arg, opt_arg, val, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "worstLimit" => {
                let a: Option<PlanLimits> = opt_arg(args, 0)?;
                let b: Option<PlanLimits> = opt_arg(args, 1)?;
                val(worst_limit(a.as_ref(), b.as_ref()))
            }
            "limitsStale" => {
                let a: Option<PlanLimits> = opt_arg(args, 0)?;
                val(limits_stale(a.as_ref(), arg(args, 1)?))
            }
            "limitRisk" => {
                let a: Option<PlanLimits> = opt_arg(args, 0)?;
                let b: Option<PlanLimits> = opt_arg(args, 1)?;
                let within: Option<i64> = opt_arg(args, 3)?;
                let only: Option<Provider> = opt_arg(args, 4)?;
                val(limit_risk(a.as_ref(), b.as_ref(), arg(args, 2)?, within, only))
            }
            _ => Err(String::new()),
        }
    };
    matches!(f, "worstLimit" | "limitsStale" | "limitRisk").then(run)
}
