use core_vm::merge::{parse_conflicts, resolve_conflict, Pick};
use core_vm::pr::{can_merge, chip_state, ci_look, elapsed_ms, elapsed_parts, error_key, panel_state, permission_label, read_method, run_look, toast_parts, write_method, CiEntry, GhFail, GhPr, PanelInput, PrLookup};
use serde_json::{json, Value};

use super::support::{arg, num, opt_arg, val, Env, Outcome};

type R = Result<Value, String>;

fn s(args: &[Value], i: usize) -> Result<String, String> {
    arg::<String>(args, i)
}

fn merge_mod(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "parseConflicts" => s(args, 0).and_then(|t| val(parse_conflicts(&t))),
        "resolveConflict" => s(args, 0).and_then(|t| {
            let i = args.get(1).and_then(Value::as_u64).unwrap_or(0) as usize;
            Ok(json!(resolve_conflict(&t, i, arg::<Pick>(args, 2)?)))
        }),
        _ => return None,
    };
    Some(r)
}

fn str_at<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

fn pr_mod(f: &str, args: &[Value]) -> Option<R> {
    let a0 = args.first().cloned().unwrap_or(Value::Null);
    let r = match f {
        "ciLook" => val(ci_look(a0.as_str().unwrap_or(""))),
        "runLook" => val(run_look(a0.as_str().unwrap_or(""))),
        "elapsedMs" => Ok(elapsed_ms(str_at(&a0, "startedAt"), str_at(&a0, "completedAt"), args.get(1).and_then(Value::as_f64).unwrap_or(0.0)).map_or(Value::Null, num)),
        "elapsedParts" => val(elapsed_parts(a0.as_f64().unwrap_or(0.0))),
        "permissionLabel" => Ok(json!(permission_label(a0.as_str()))),
        "panelState" => (|| -> R {
            let fail: Option<GhFail> = match a0.get("fail") {
                None | Some(Value::Null) => None,
                Some(v) => Some(serde_json::from_value(v.clone()).map_err(|e| e.to_string())?),
            };
            let pr = match a0.get("pr") {
                None => PrLookup::Loading,
                Some(Value::Null) => PrLookup::None,
                Some(v) => PrLookup::Found(serde_json::from_value::<GhPr>(v.clone()).map_err(|e| e.to_string())?),
            };
            let o = |k: &str| str_at(&a0, k).map(String::from);
            val(panel_state(&PanelInput { fail, pr, branch: o("branch"), base: o("base"), upstream: o("upstream"), ahead: a0.get("ahead").and_then(Value::as_i64).unwrap_or(0) }))
        })(),
        "canMerge" => arg::<GhPr>(args, 0).map(|p| json!(can_merge(&p))),
        "errorKey" => Ok(json!(error_key(a0.as_str()))),
        "chipState" => opt_arg::<CiEntry>(args, 0).and_then(|e| val(chip_state(e.as_ref(), args.get(1).and_then(Value::as_f64).unwrap_or(0.0) as i64))),
        "toastParts" => {
            let failed = a0.get("failed").and_then(Value::as_array).map_or(0, Vec::len);
            val(toast_parts(str_at(&a0, "state").unwrap_or(""), failed, a0.get("timedOut").and_then(Value::as_bool).unwrap_or(false)))
        }
        _ => return None,
    };
    Some(r)
}

fn pr_prefs_mod(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "readMethodFrom" => opt_arg::<String>(args, 0).and_then(|raw| Ok(json!(read_method(raw.as_deref(), &s(args, 1)?)))),
        "writeMethodTo" => opt_arg::<String>(args, 0).and_then(|raw| Ok(json!(write_method(raw.as_deref(), &s(args, 1)?, &s(args, 2)?)))),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    match module {
        "merge_conflicts" => merge_mod(f, args),
        "pr_view" => pr_mod(f, args),
        "pr_prefs" => pr_prefs_mod(f, args),
        _ => None,
    }
}
