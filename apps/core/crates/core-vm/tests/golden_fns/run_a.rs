use std::collections::{HashMap, HashSet};

use core_vm::run::apk::{apk_of, should_auto_offer};
use core_vm::run::auto_reload::{agents_finished, auto_reload_action, AgentStatusRow};
use core_vm::run::history::{compare_runs, default_compare, exit_tone, format_duration, normalize_line, RunHistoryEntry, RunLogLine};
use core_vm::run::multi::{pick_devices, variant_of, VariantId};
use core_vm::run::multi_deps::issue_text;
use core_vm::run::ui::{
    config_changes, config_issues, fits_platforms, is_error_line, issue_key, move_item, new_config, project_mark, run_badge, run_step, tidy_issue_text, EnvIssue, EnvRow, RunDevice, RunProject, RunSession, RunTemplates,
};
use serde_json::{json, Value};

use super::agent_tools::{by_first, calls_of, raw, R};
use super::support::{arg, opt_arg, val, Env, Outcome};

fn ui(f: &str, args: &[Value]) -> R {
    match f {
        "issueKey" => (|| {
            let table = calls_of(&raw(args, 2));
            let te = |k: &str| by_first(&table, k).as_bool().unwrap_or(false);
            val(issue_key(&arg::<EnvIssue>(args, 0)?, &arg::<Vec<String>>(args, 1)?, &te))
        })(),
        "tidyIssueText" => arg::<String>(args, 0).map(|t| json!(tidy_issue_text(&t))),
        "runBadge" => arg::<Vec<RunSession>>(args, 0).map(|l| json!(run_badge(&l))),
        "configChanges" => (|| val(config_changes(&arg::<Vec<Value>>(args, 0)?, &arg::<Vec<Value>>(args, 1)?)))(),
        "configIssues" => (|| val(config_issues(&arg::<Value>(args, 0)?, &arg::<Vec<EnvRow>>(args, 1)?)))(),
        "moveItem" => (|| val(move_item(&arg::<Vec<Value>>(args, 0)?, arg(args, 1)?, arg(args, 2)?)))(),
        "newConfig" => (|| {
            let templates: Option<RunTemplates> = opt_arg(args, 5)?;
            Ok(new_config(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, &arg::<Vec<RunProject>>(args, 3)?, &arg::<String>(args, 4)?, templates.as_ref()))
        })(),
        "fitsPlatforms" => (|| Ok(json!(fits_platforms(&arg::<RunDevice>(args, 0)?, &arg::<Vec<String>>(args, 1)?))))(),
        "isErrorLine" => arg::<String>(args, 0).map(|t| json!(is_error_line(&t))),
        "projectMark" => arg::<RunProject>(args, 0).and_then(|p| val(project_mark(&p))),
        "runStep" => opt_arg::<RunSession>(args, 0).and_then(|s| val(run_step(s.as_ref()))),
        _ => Err(format!("run_ui: unknown fn {f}")),
    }
}

fn history(f: &str, args: &[Value]) -> R {
    match f {
        "normalizeLine" => arg::<String>(args, 0).map(|t| json!(normalize_line(&t))),
        "compareRuns" => (|| {
            val(compare_runs(&arg::<RunHistoryEntry>(args, 0)?, &arg::<RunHistoryEntry>(args, 1)?, &arg::<Vec<RunLogLine>>(args, 2)?, &arg::<Vec<RunLogLine>>(args, 3)?))
        })(),
        "formatDuration" => opt_arg::<f64>(args, 0).map(|ms| json!(format_duration(ms))),
        "exitTone" => arg::<RunHistoryEntry>(args, 0).map(|e| json!(exit_tone(e.end, e.exit_code))),
        "defaultCompare" => arg::<Vec<RunHistoryEntry>>(args, 0).and_then(|l| val(default_compare(&l))),
        _ => Err(format!("run_history: unknown fn {f}")),
    }
}

fn auto_reload(f: &str, args: &[Value]) -> R {
    match f {
        "agentsFinished" => (|| {
            let mut prev = arg::<HashMap<String, String>>(args, 0)?;
            Ok(json!(agents_finished(&mut prev, &arg::<Vec<AgentStatusRow>>(args, 1)?)))
        })(),
        "autoReloadAction" => opt_arg::<RunSession>(args, 0).map(|s| json!(auto_reload_action(s.as_ref()))),
        _ => Err(format!("run_auto_reload: unknown fn {f}")),
    }
}

fn apk(f: &str, args: &[Value]) -> R {
    match f {
        "apkOf" => opt_arg::<RunSession>(args, 0).and_then(|s| val(apk_of(s.as_ref()))),
        "shouldAutoOffer" => (|| {
            let offered: HashSet<String> = arg::<Vec<String>>(args, 3)?.into_iter().collect();
            Ok(json!(should_auto_offer(opt_arg::<RunSession>(args, 0)?.as_ref(), &arg::<RunSession>(args, 1)?, &arg::<Vec<String>>(args, 2)?, &offered)))
        })(),
        _ => Err(format!("run_apk: unknown fn {f}")),
    }
}

fn multi(f: &str, args: &[Value]) -> R {
    match f {
        "pickDevices" => arg::<Vec<String>>(args, 0).map(|l| json!(pick_devices(&l))),
        "variantOf" => arg::<VariantId>(args, 0).and_then(|id| val(variant_of(id))),
        _ => Err(format!("run_multi: unknown fn {f}")),
    }
}

fn multi_deps(f: &str, args: &[Value]) -> R {
    match f {
        "issueText" => opt_arg::<EnvIssue>(args, 0).map(|i| json!(issue_text(i.as_ref()))),
        _ => Err(format!("run_multi_deps: unknown fn {f}")),
    }
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    Some(match module {
        "run_ui" => ui(f, args),
        "run_history" => history(f, args),
        "run_auto_reload" => auto_reload(f, args),
        "run_apk" => apk(f, args),
        "run_multi" => multi(f, args),
        "run_multi_deps" => multi_deps(f, args),
        _ => return None,
    })
}
