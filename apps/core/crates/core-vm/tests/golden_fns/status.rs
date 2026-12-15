use core_vm::derive::inbox::{parse_remote_inbox, sort_inbox, RemoteInbox};
use core_vm::derive::status::{
    clean_agent_status, clean_status_text, is_agent_finished, is_quiet, is_status_stale, main_agent_status, map_registry_status,
    map_task_notification_status, normalize_agent_status, normalize_terminal_status, parse_agent_status, parse_status_event, progress_pct,
    status_meta, wait_reason,
};
use serde_json::Value;

use super::support::{arg, opt_arg, val, Env, Outcome};

const FNS: &[&str] = &[
    "waitReason",
    "mapRegistryStatus",
    "mapTaskNotificationStatus",
    "mainAgentStatus",
    "normalizeTerminalStatus",
    "normalizeAgentStatus",
    "isAgentFinished",
    "statusMeta",
    "isQuiet",
    "cleanStatusText",
    "parseAgentStatus",
    "cleanAgentStatus",
    "isStatusStale",
    "parseStatusEvent",
    "progressPct",
    "parseRemoteInbox",
    "sortInbox",
];

fn first(args: &[Value]) -> Value {
    args.first().cloned().unwrap_or(Value::Null)
}

fn field(args: &[Value], k: &str) -> Option<f64> {
    args.first().and_then(|v| v.get(k)).and_then(Value::as_f64)
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        let s = || opt_arg::<String>(args, 0);
        match f {
            "waitReason" => val(wait_reason(s()?.as_deref())),
            "mapRegistryStatus" => val(map_registry_status(s()?.as_deref())),
            "mapTaskNotificationStatus" => val(map_task_notification_status(s()?.as_deref())),
            "mainAgentStatus" => val(main_agent_status(arg(args, 0)?)),
            "normalizeTerminalStatus" => val(normalize_terminal_status(&first(args))),
            "normalizeAgentStatus" => val(normalize_agent_status(&first(args))),
            "isAgentFinished" => val(is_agent_finished(arg(args, 0)?)),
            "statusMeta" => val(status_meta(s()?.as_deref())),
            "isQuiet" => val(is_quiet(&arg::<String>(args, 0)?)),
            "cleanStatusText" => val(clean_status_text(args.first(), arg(args, 1)?)),
            "parseAgentStatus" => val(parse_agent_status(&arg::<String>(args, 0)?, arg(args, 1)?)),
            "cleanAgentStatus" => val(clean_agent_status(&first(args))),
            "isStatusStale" => val(is_status_stale(field(args, "updatedAt").unwrap_or(f64::NAN), arg(args, 1)?)),
            "parseStatusEvent" => val(parse_status_event(&first(args))),
            "progressPct" => val(progress_pct(field(args, "progress"))),
            "parseRemoteInbox" => val(parse_remote_inbox(&first(args))),
            "sortInbox" => val(sort_inbox(&arg::<Vec<RemoteInbox>>(args, 0)?)),
            _ => Err(String::new()),
        }
    };
    FNS.contains(&f).then(run)
}
