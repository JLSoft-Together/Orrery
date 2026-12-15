use std::collections::{BTreeMap, BTreeSet};

use core_store::model::ActivityEvent;
use core_store::resources::{ResKind, ResourceReport};
use core_vm::derive::away::summarize_activity;
use core_vm::derive::counts::{clean_question, clip, folder_of, tray_counts, tray_payload, TrayCountTerminal, TrayItem, TrayTerminal};
use core_vm::derive::inbox::{InboxReason, RemoteInbox};
use core_vm::derive::remote_summary::{build_summary, groups_of_tab, question_of, summary_hash, PaneFacts, RemoteSnapshot, SummaryInput};
use core_vm::derive::resources::{format_bytes, format_cpu, is_busy_daemon, is_daemon_kind, local_url, port_rows, span_parts};
use core_vm::notify::badge::{badge_count, has_fresh, need_ids, needs_answer, should_flash, FlashInput};
use core_vm::notify::breaks::{break_anchor, break_slot, next_break_at};
use core_vm::notify::grouping::{group_counts, group_lead, group_names, group_tag, is_merged, join_group, GroupMember, GroupState};
use core_vm::notify::level::{level_allows, level_for, parse_levels, root_key, with_level, LevelMap, NotifyLevel};
use core_vm::workspace::layout::LayoutNode;
use core_vm::workspace::{Pane, Tab};
use serde::Deserialize;
use serde_json::{json, Value};

use super::agent_tools::{calls_of, R};
use super::support::{arg, opt_arg, val, Env, Outcome};

fn float(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn opt_float(args: &[Value], i: usize) -> Option<f64> {
    args.get(i).and_then(Value::as_f64)
}

fn opt_string(args: &[Value], i: usize) -> Result<Option<String>, String> {
    opt_arg::<String>(args, i)
}

fn grouping(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "joinGroup" => (|| val(join_group(opt_arg::<GroupState>(args, 0)?.as_ref(), float(args, 1)?, arg::<GroupMember>(args, 2)?)))(),
        "isMerged" => arg::<GroupState>(args, 0).map(|s| json!(is_merged(&s))),
        "groupCounts" => arg::<GroupState>(args, 0).and_then(|s| val(group_counts(&s))),
        "groupLead" => arg::<GroupState>(args, 0).and_then(|s| val(group_lead(&s))),
        "groupNames" => arg::<GroupState>(args, 0).and_then(|s| val(group_names(&s))),
        "groupTag" => arg::<GroupState>(args, 0).map(|s| json!(group_tag(&s))),
        _ => return None,
    };
    Some(r)
}

#[derive(Deserialize)]
struct NeedItem {
    id: String,
    reason: InboxReason,
}

fn badge(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "needsAnswer" => arg::<InboxReason>(args, 0).map(|r| json!(needs_answer(r))),
        "needIds" => arg::<Vec<NeedItem>>(args, 0).map(|i| json!(need_ids(i.iter().map(|x| (x.id.as_str(), x.reason))))),
        "badgeCount" => arg::<Vec<NeedItem>>(args, 0).map(|i| json!(badge_count(i.iter().map(|x| (x.id.as_str(), x.reason))))),
        "hasFresh" => (|| {
            let prev: BTreeSet<String> = arg::<Vec<String>>(args, 0)?.into_iter().collect();
            Ok(json!(has_fresh(&prev, &arg::<Vec<String>>(args, 1)?)))
        })(),
        "shouldFlash" => {
            let v = args.first().cloned().unwrap_or(Value::Null);
            let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
            Ok(json!(should_flash(FlashInput { enabled: b("enabled"), fresh: b("fresh"), focused: b("focused"), quiet: b("quiet") })))
        }
        _ => return None,
    };
    Some(r)
}

fn level(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "rootKey" => arg::<String>(args, 0).map(|p| json!(root_key(&p))),
        "levelFor" => (|| Ok(json!(level_for(&arg::<LevelMap>(args, 0)?, opt_string(args, 1)?.as_deref()))))(),
        "levelAllows" => (|| Ok(json!(level_allows(arg::<NotifyLevel>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "withLevel" => (|| val(with_level(&arg::<LevelMap>(args, 0)?, &arg::<String>(args, 1)?, arg::<NotifyLevel>(args, 2)?)))(),
        "parseLevels" => opt_string(args, 0).and_then(|r| val(parse_levels(r.as_deref()))),
        _ => return None,
    };
    Some(r)
}

type Allows = Box<dyn Fn(Option<&str>) -> bool>;

fn allows_fn(v: Option<&Value>) -> Allows {
    let table = calls_of(v.unwrap_or(&Value::Null));
    Box::new(move |cwd: Option<&str>| {
        let key = cwd.map_or(Value::Null, |c| json!(c));
        table.iter().find(|(i, _)| i.first() == Some(&key)).and_then(|(_, o)| o.as_bool()).unwrap_or(true)
    })
}

fn tray(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "clip" => (|| Ok(json!(clip(&arg::<String>(args, 0)?, opt_arg::<usize>(args, 1)?.unwrap_or(60)))))(),
        "cleanQuestion" => opt_string(args, 0).map(|q| json!(clean_question(q.as_deref()))),
        "folderOf" => opt_string(args, 0).map(|c| json!(folder_of(c.as_deref()))),
        "trayPayload" => (|| {
            let items = arg::<Vec<TrayItem>>(args, 0)?;
            let by_id = arg::<BTreeMap<String, TrayTerminal>>(args, 1)?;
            let allows = allows_fn(args.get(2));
            val(tray_payload(&items, &by_id, &*allows))
        })(),
        "trayCounts" => (|| {
            let list = arg::<Vec<TrayCountTerminal>>(args, 0)?;
            let allows = allows_fn(args.get(1));
            val(tray_counts(&list, &*allows))
        })(),
        _ => return None,
    };
    Some(r)
}

fn breaks(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let now = |i: usize| float(args, i);
    let r = match f {
        "breakAnchor" => (|| {
            let now_ms = now(1)?;
            Ok(json!(break_anchor(opt_string(args, 0)?.as_deref(), now_ms, env.offset_min(now_ms as i64))))
        })(),
        "breakSlot" => (|| Ok(json!(break_slot(float(args, 0)?, now(1)?))))(),
        "nextBreakAt" => (|| Ok(json!(next_break_at(float(args, 0)?, now(1)?))))(),
        _ => return None,
    };
    Some(r)
}

fn away(f: &str, args: &[Value]) -> Option<R> {
    if f != "summarizeActivity" {
        return None;
    }
    Some((|| val(summarize_activity(&arg::<Vec<ActivityEvent>>(args, 0)?, float(args, 1)?)))())
}

fn res_lib(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let locale = env_locale(args, env);
    let r = match f {
        "portRows" => opt_arg::<ResourceReport>(args, 0).and_then(|r| val(port_rows(r.as_ref()))),
        "formatBytes" => Ok(json!(format_bytes(opt_float(args, 0), &locale))),
        "formatCpu" => Ok(json!(format_cpu(opt_float(args, 0), &locale))),
        "spanParts" => float(args, 0).and_then(|ms| val(span_parts(ms))),
        "isBusyDaemon" => (|| {
            let s = args.first().cloned().unwrap_or(Value::Null);
            let kind: ResKind = serde_json::from_value(s["kind"].clone()).map_err(|e| e.to_string())?;
            Ok(json!(is_busy_daemon(kind, s["lastBusyAt"].as_f64(), float(args, 1)?)))
        })(),
        "isDaemonKind" => arg::<ResKind>(args, 0).map(|k| json!(is_daemon_kind(k))),
        "localUrl" => float(args, 0).map(|p| json!(local_url(p as u64))),
        _ => return None,
    };
    Some(r)
}

fn env_locale(args: &[Value], env: &Env) -> String {
    args.get(1).and_then(Value::as_str).map_or_else(|| env.locale.clone(), String::from)
}

fn by_pane(table: &[(Vec<Value>, Value)], pane: &Pane) -> Value {
    table.iter().find(|(i, _)| i.first().and_then(|p| p.get("key")).and_then(Value::as_str) == Some(pane.key.as_str())).map_or(Value::Null, |(_, o)| o.clone())
}

fn summary(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "buildSummary" => build(args),
        "summaryHash" => arg::<RemoteSnapshot>(args, 0).map(|s| json!(summary_hash(&s))),
        "questionOf" => opt_string(args, 0).map(|w| json!(question_of(w.as_deref()))),
        "groupsOfTab" => arg::<LayoutNode>(args, 0).and_then(|n| val(groups_of_tab(&n))),
        _ => return None,
    };
    Some(r)
}

fn build(args: &[Value]) -> R {
    let input = args.first().cloned().unwrap_or(Value::Null);
    let tabs: Vec<Tab> = serde_json::from_value(input["tabs"].clone()).map_err(|e| e.to_string())?;
    let panes: Vec<Pane> = serde_json::from_value(input["panes"].clone()).map_err(|e| e.to_string())?;
    let table = |k: &str| input.get(k).filter(|v| v.get("$fn").is_some()).map(calls_of);
    let facts_t = table("facts").unwrap_or_default();
    let inbox_t = table("inbox");
    let menu_t = table("menu");
    let snooze_t = table("snoozed");
    let facts = |p: &Pane| serde_json::from_value::<PaneFacts>(by_pane(&facts_t, p)).unwrap_or_default();
    let inbox = |p: &Pane| inbox_t.as_ref().and_then(|t| serde_json::from_value::<RemoteInbox>(by_pane(t, p)).ok());
    let menu = |p: &Pane| menu_t.as_ref().map(|t| by_pane(t, p)).filter(|v| !v.is_null());
    let snoozed = |p: &Pane| snooze_t.as_ref().is_some_and(|t| by_pane(t, p) == Value::Bool(true));
    let built = build_summary(
        &SummaryInput {
            tabs: &tabs,
            panes: &panes,
            closed_count: input["closedCount"].as_f64().unwrap_or(0.0),
            facts: &facts,
            inbox: inbox_t.as_ref().map(|_| &inbox as &dyn Fn(&Pane) -> Option<RemoteInbox>),
            menu: menu_t.as_ref().map(|_| &menu as &dyn Fn(&Pane) -> Option<Value>),
            snoozed: snooze_t.as_ref().map(|_| &snoozed as &dyn Fn(&Pane) -> bool),
        },
        float(args, 1)?,
    );
    val(built)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "notify_grouping" => grouping(f, args),
        "notify_badge" => badge(f, args),
        "notify_level" => level(f, args),
        "notify_tray" => tray(f, args),
        "breaks" => breaks(f, args, env),
        "away" => away(f, args),
        "res_lib" => res_lib(f, args, env),
        "remote_summary" => summary(f, args),
        _ => None,
    }
}
