use std::collections::BTreeMap;

use core_vm::agent_tools::commit::suggest_commit_message;
use core_vm::agent_tools::ctx::{context_crossings, context_over_warn, display_path, group_sources, kb, measured, parse_warned, serialize_warned, start_bytes, ContextSample, CtxSource};
use core_vm::agent_tools::perm::{advise_rules, denied_tools, edited_rule, suggest_for, tickable, DeniedSession, PermAdvice, PermAsk, PermRuleSet};
use core_vm::agent_tools::tools::{
    can_restart_with_resume, draft_key, draft_of, error_key, filter_rows, group_target, is_unused, mcp_calls, pending_changes, plugin_calls, set_draft, set_group, show_filter, shown_enabled, sort_mcp, sort_plugins,
    tool_key, tools_entry_visible, unused_draft, with_changes, with_enabled, Draft, ToolChange, ToolRow, UsageData,
};
use core_vm::agent_tools::touches::TouchSpan;
use core_vm::agent_tools::turn::{add_paths, edge_signature, edit_paths, filter_entries, merge_turn, parse_turns, serialize_turns, split_by_session, step_edges, turn_start_of, valid_filter, EdgeTerminal, SavedTurns, SessionGroup, TurnEdge, TurnEdits, TurnSplit, MAX_TURN_PATHS};
use core_vm::agent_tools::turn_review::{cp_label, latest_turn_pair, parse_cp_label, turn_pair, Checkpoint};
use serde_json::{json, Value};

use super::agent_tools::{by_first, calls_of, key_fn, opt_str, raw, sorted, R};
use super::support::{arg, opt_arg, val, Env, Outcome};

fn perm(f: &str, args: &[Value]) -> Option<R> {
    let set = |i: usize| -> Result<PermRuleSet, String> { Ok(opt_arg(args, i)?.unwrap_or_default()) };
    let r = match f {
        "suggestFor" => arg::<PermAsk>(args, 0).and_then(|a| val(suggest_for(&a))),
        "adviseRules" => (|| val(advise_rules(&arg::<Vec<PermAsk>>(args, 0)?, &set(1)?, &set(2)?)))(),
        "tickable" => arg::<PermAdvice>(args, 0).map(|a| json!(tickable(&a))),
        "editedRule" => arg::<String>(args, 0).and_then(|t| val(edited_rule(&t))),
        "deniedTools" => (|| {
            let table = calls_of(&raw(args, 1));
            let out = denied_tools(&arg::<Vec<DeniedSession>>(args, 0)?, &|cwd| by_first(&table, cwd).as_bool().unwrap_or(false));
            Ok(json!({ "total": out.total, "tools": out.tools }))
        })(),
        _ => return None,
    };
    Some(r)
}

fn ctx(f: &str, args: &[Value]) -> Option<R> {
    let files = || arg::<Vec<CtxSource>>(args, 0);
    let r = match f {
        "groupSources" => files().and_then(|l| val(group_sources(&l))),
        "startBytes" => files().map(|l| json!(start_bytes(&l))),
        "kb" => arg::<f64>(args, 0).map(|b| json!(kb(b))),
        "measured" => val(measured(args.first().filter(|v| v.is_object()))),
        "displayPath" => (|| Ok(json!(display_path(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, opt_str(args, 2).as_deref()))))(),
        "contextOverWarn" => (|| Ok(json!(context_over_warn(opt_arg(args, 0)?, arg(args, 1)?))))(),
        "contextCrossings" => (|| {
            let out = context_crossings(&arg::<Vec<String>>(args, 0)?, &arg::<Vec<ContextSample>>(args, 1)?, arg(args, 2)?);
            Ok(json!({ "fire": out.fire, "armed": sorted(out.armed) }))
        })(),
        "parseWarned" => Ok(sorted(parse_warned(opt_str(args, 0).as_deref()))),
        "serializeWarned" => arg::<Vec<String>>(args, 0).map(|a| json!(serialize_warned(&a))),
        "suggestCommitMessage" => Ok(json!(suggest_commit_message(opt_str(args, 0).as_deref()))),
        _ => return None,
    };
    Some(r)
}

fn tools(f: &str, args: &[Value]) -> Option<R> {
    let rows = |i: usize| arg::<Vec<ToolRow>>(args, i);
    let row = |i: usize| arg::<ToolRow>(args, i);
    let draft = || -> Result<Draft, String> { arg(args, 0) };
    let kind = || arg::<String>(args, 1);
    let usage = |i: usize| opt_arg::<UsageData>(args, i);
    let flag = |v: &Value, k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let r = match f {
        "sortMcp" => rows(0).and_then(|r| val(sort_mcp(&r))),
        "sortPlugins" => rows(0).and_then(|r| val(sort_plugins(&r))),
        "filterRows" => (|| val(filter_rows(&rows(0)?, &arg::<String>(args, 1)?)))(),
        "showFilter" => (|| Ok(json!(show_filter(arg(args, 0)?, arg(args, 1)?))))(),
        "withEnabled" => (|| val(with_enabled(&rows(0)?, &arg::<String>(args, 1)?, arg(args, 2)?)))(),
        "errorKey" => arg::<String>(args, 0).map(|c| json!(error_key(&c))),
        "canRestartWithResume" => Ok(json!(can_restart_with_resume(raw(args, 0).get("state").and_then(Value::as_str), opt_str(args, 1).as_deref()))),
        "toolsEntryVisible" => {
            let s = raw(args, 0);
            Ok(json!(tools_entry_visible(flag(&s, "hasApi"), flag(&s, "hasCwd"), flag(&s, "claude"), flag(&s, "ended"))))
        }
        "draftKey" => (|| Ok(json!(draft_key(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "shownEnabled" => (|| Ok(json!(shown_enabled(&draft()?, &kind()?, &row(2)?))))(),
        "setDraft" => (|| val(set_draft(&draft()?, &kind()?, &row(2)?, arg(args, 3)?)))(),
        "pendingChanges" => (|| val(pending_changes(&draft()?, &rows(1)?, &rows(2)?)))(),
        "draftOf" => arg::<Vec<ToolChange>>(args, 0).and_then(|c| val(draft_of(&c))),
        "withChanges" => (|| val(with_changes(&rows(0)?, &kind()?, &arg::<Vec<ToolChange>>(args, 2)?)))(),
        "groupTarget" => (|| val(group_target(&draft()?, &kind()?, &rows(2)?)))(),
        "setGroup" => (|| val(set_group(&draft()?, &kind()?, &rows(2)?, arg(args, 3)?)))(),
        "toolKey" => arg::<String>(args, 0).map(|n| json!(tool_key(&n))),
        "mcpCalls" => (|| Ok(json!(mcp_calls(&arg(args, 0)?, &arg::<String>(args, 1)?))))(),
        "pluginCalls" => (|| Ok(json!(plugin_calls(&arg(args, 0)?, &arg::<String>(args, 1)?))))(),
        "isUnused" => (|| Ok(json!(is_unused(usage(0)?.as_ref(), &row(1)?))))(),
        "unusedDraft" => (|| val(unused_draft(&draft()?, usage(1)?.as_ref(), &rows(2)?)))(),
        _ => return None,
    };
    Some(r)
}

fn turn_value(t: &TurnEdits) -> R {
    let mut v = val(t)?;
    v["paths"] = sorted(t.paths.iter().cloned().collect());
    Ok(v)
}

fn split_of(v: &Value) -> Result<TurnSplit<Value>, String> {
    let sessions = v.get("sessions").and_then(Value::as_array).cloned().unwrap_or_default();
    let sessions = sessions
        .iter()
        .map(|s| SessionGroup {
            terminal_id: s.get("terminalId").and_then(Value::as_str).unwrap_or("").to_string(),
            name: s.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
            entries: s.get("entries").and_then(Value::as_array).cloned().unwrap_or_default(),
        })
        .collect();
    let owners: BTreeMap<String, Vec<String>> = serde_json::from_value(v.get("owners").cloned().unwrap_or(json!({}))).map_err(|e| e.to_string())?;
    Ok(TurnSplit { sessions, unknown: v.get("unknown").and_then(Value::as_array).cloned().unwrap_or_default(), owners })
}

fn saved_value(s: &SavedTurns) -> R {
    let list = |l: &[TurnEdits]| l.iter().map(turn_value).collect::<Result<Vec<_>, _>>();
    Ok(json!({ "current": list(&s.current)?, "last": list(&s.last)? }))
}

fn turn(f: &str, args: &[Value]) -> Option<R> {
    let t = |i: usize| arg::<TurnEdits>(args, i);
    let max = |i: usize| -> Result<usize, String> { Ok(opt_arg(args, i)?.unwrap_or(MAX_TURN_PATHS)) };
    let r = match f {
        "turnStartOf" => (|| Ok(json!(turn_start_of(opt_arg(args, 0)?, arg(args, 1)?))))(),
        "editPaths" => (|| {
            let out = edit_paths(&arg::<Vec<TouchSpan>>(args, 0)?, arg(args, 1)?, opt_arg(args, 2)?, &*key_fn(args, 3));
            Ok(sorted(out.iter().cloned().collect()))
        })(),
        "addPaths" => (|| turn_value(&add_paths(&t(0)?, &arg::<Vec<String>>(args, 1)?, max(2)?)))(),
        "mergeTurn" => (|| turn_value(&merge_turn(opt_arg::<TurnEdits>(args, 0)?.as_ref(), &t(1)?, max(2)?)))(),
        "splitBySession" => (|| val(split_by_session(&arg::<String>(args, 0)?, &arg::<Vec<Value>>(args, 1)?, &arg::<Vec<TurnEdits>>(args, 2)?, &*key_fn(args, 3))))(),
        "filterEntries" => (|| val(filter_entries(&split_of(&raw(args, 0))?, &arg::<Vec<Value>>(args, 1)?, opt_str(args, 2).as_deref())))(),
        "validFilter" => (|| val(valid_filter(&split_of(&raw(args, 0))?, opt_str(args, 1).as_deref())))(),
        "serializeTurns" => (|| Ok(json!(serialize_turns(&arg::<Vec<TurnEdits>>(args, 0)?, &arg::<Vec<TurnEdits>>(args, 1)?))))(),
        "parseTurns" => saved_value(&parse_turns(opt_str(args, 0).as_deref())),
        "edgeSignature" => arg::<Vec<EdgeTerminal>>(args, 0).map(|l| json!(edge_signature(&l))),
        "stepEdges" => (|| val(step_edges(&arg::<BTreeMap<String, TurnEdge>>(args, 0)?, &arg::<Vec<EdgeTerminal>>(args, 1)?, arg(args, 2)?)))(),
        "cpLabel" => (|| Ok(json!(cp_label(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?))))(),
        "parseCpLabel" => arg::<String>(args, 0).and_then(|l| val(parse_cp_label(&l))),
        "turnPair" => (|| val(turn_pair(&arg::<Vec<Checkpoint>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "latestTurnPair" => (|| val(latest_turn_pair(&arg::<Vec<Checkpoint>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    match module {
        "at_perm" => perm(f, args),
        "at_ctx" | "at_ctx_warn" | "at_commit" => ctx(f, args),
        "at_tools" => tools(f, args),
        "at_turn" | "at_turn_edges" | "at_turn_review" => turn(f, args),
        _ => return None,
    }
    .or_else(|| Some(Err(format!("{module}: unknown fn {f}"))))
}
