use std::collections::{BTreeMap, BTreeSet};

use core_vm::agent_tools::clash::{add_ignored, clash_key, clash_list, clashes_by_terminal, is_under, new_clashes, others_of, pair_keys, parse_ignored, prune_ignored, rel_path, remove_ignored, summarize, Clash, IgnoredFile, MAX_IGNORED, TIP_FILES};
use core_vm::agent_tools::overlap::{intersect, overlap_hits, root_key, CheckoutChanges};
use core_vm::agent_tools::plan::{next_state, parse_plan_items, pending_items, plan_counts, sort_plan_files, split_lines, toggle_item, PlanFile, PlanItem, PlanState};
use core_vm::agent_tools::queue::{add_item, edit_item, empty_queue, move_item, parse_queue, remove_item, serialize_queue, set_paused, should_auto_fill, take_next, turn_ended, PromptQueue};
use core_vm::agent_tools::resume::{clean_text, delay_to, fill_order, next_fire, parse_entries, reset_at_of, reset_label, split_due, upsert, without, ResumeEntry};
use core_vm::agent_tools::touches::{build_touch_index, is_fresh, FileTouchInfo, TouchIndex, TouchSpan, TouchTerminal};
use core_vm::agent_tools::who::{checkout_of, who_is_editing, EditorPane};
use core_vm::git_view::changes::path_key;
use serde_json::{json, Map, Value};

use super::support::{arg, opt_arg, val, Env, Outcome};

pub type R = Result<Value, String>;

pub fn raw(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

pub fn opt_str(args: &[Value], i: usize) -> Option<String> {
    args.get(i).and_then(Value::as_str).map(String::from)
}

pub fn calls_of(v: &Value) -> Vec<(Vec<Value>, Value)> {
    v.get("calls").and_then(Value::as_array).map_or_else(Vec::new, |a| {
        a.iter().map(|c| (c.get("input").and_then(Value::as_array).cloned().unwrap_or_default(), c.get("output").cloned().unwrap_or(Value::Null))).collect()
    })
}

pub fn by_first(table: &[(Vec<Value>, Value)], first: &str) -> Value {
    table.iter().find(|(i, _)| i.first().and_then(Value::as_str) == Some(first)).map_or(Value::Null, |(_, o)| o.clone())
}

pub fn key_fn(args: &[Value], i: usize) -> Box<dyn Fn(&str) -> String> {
    match args.get(i).filter(|v| v.get("$fn").is_some()) {
        Some(v) => {
            let table = calls_of(v);
            Box::new(move |p: &str| by_first(&table, p).as_str().unwrap_or(p).to_string())
        }
        None => Box::new(|p: &str| path_key(p, false)),
    }
}

pub fn sorted(mut v: Vec<String>) -> Value {
    v.sort();
    json!(v)
}

fn index_value(ix: &TouchIndex) -> R {
    let mut files = Map::new();
    for (k, f) in &ix.files {
        files.insert(k.clone(), val(f)?);
    }
    Ok(json!({ "files": files, "dirs": val(&ix.dirs)? }))
}

fn index_of(v: &Value) -> Result<TouchIndex, String> {
    let files = v.get("files").and_then(Value::as_object).map_or_else(Vec::new, |o| o.iter().map(|(k, f)| (k.clone(), f.clone())).collect());
    let files = files.into_iter().map(|(k, f)| serde_json::from_value::<FileTouchInfo>(f).map(|f| (k, f)).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
    Ok(TouchIndex { files, dirs: serde_json::from_value(v.get("dirs").cloned().unwrap_or(json!({}))).map_err(|e| e.to_string())? })
}

fn queue(f: &str, args: &[Value]) -> Option<R> {
    let q = || arg::<PromptQueue>(args, 0);
    let s = |i: usize| opt_str(args, i);
    let r = match f {
        "emptyQueue" => val(empty_queue()),
        "addItem" => (|| val(add_item(&q()?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?)))(),
        "editItem" => (|| val(edit_item(&q()?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?)))(),
        "removeItem" => (|| val(remove_item(&q()?, &arg::<String>(args, 1)?)))(),
        "moveItem" => (|| val(move_item(&q()?, &arg::<String>(args, 1)?, arg(args, 2)?)))(),
        "setPaused" => (|| val(set_paused(&q()?, arg(args, 1)?)))(),
        "takeNext" => q().map(|q| take_next(&q).map_or(Value::Null, |(item, queue)| json!({ "item": item, "queue": queue }))),
        "turnEnded" => Ok(json!(turn_ended(s(0).as_deref(), s(1).as_deref()))),
        "shouldAutoFill" => q().map(|q| json!(should_auto_fill(&q, s(1).as_deref(), s(2).as_deref()))),
        "parseQueue" => val(parse_queue(s(0).as_deref())),
        "serializeQueue" => q().and_then(|q| val(serialize_queue(&q))),
        _ => return None,
    };
    Some(r)
}

fn resume(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let list = || arg::<Vec<ResumeEntry>>(args, 0);
    let r = match f {
        "resetAtOf" => (|| val(reset_at_of(raw(args, 0).get("resetsAt").and_then(Value::as_str), arg(args, 1)?)))(),
        "upsert" => (|| val(upsert(&list()?, arg(args, 1)?)))(),
        "without" => (|| val(without(&list()?, &arg::<String>(args, 1)?)))(),
        "nextFire" => list().and_then(|l| val(next_fire(&l))),
        "splitDue" => (|| {
            let (due, rest) = split_due(&list()?, arg(args, 1)?);
            Ok(json!({ "due": due, "rest": rest }))
        })(),
        "fillOrder" => list().and_then(|l| val(fill_order(&l))),
        "delayTo" => (|| Ok(json!(delay_to(arg(args, 0)?, arg(args, 1)?))))(),
        "cleanText" => arg::<String>(args, 0).map(|t| json!(clean_text(&t))),
        "parseEntries" => (|| val(parse_entries(opt_str(args, 0).as_deref(), arg(args, 1)?)))(),
        "resetLabel" => (|| Ok(json!(reset_label(arg(args, 0)?, arg(args, 1)?, &arg::<String>(args, 2)?, |ms| env.offset_min(ms as i64)))))(),
        _ => return None,
    };
    Some(r)
}

fn touches(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "isFresh" => (|| Ok(json!(is_fresh(&arg::<TouchSpan>(args, 0)?, &arg::<TouchTerminal>(args, 1)?, arg(args, 2)?))))(),
        "buildTouchIndex" => (|| {
            let terms: BTreeMap<String, TouchTerminal> = arg(args, 1)?;
            index_value(&build_touch_index(&arg::<Vec<TouchSpan>>(args, 0)?, &terms, arg(args, 2)?, key_fn(args, 3)))
        })(),
        _ => return None,
    };
    Some(r)
}

fn clash(f: &str, args: &[Value]) -> Option<R> {
    let c = || arg::<Clash>(args, 0);
    let ignored = || arg::<Vec<IgnoredFile>>(args, 0);
    let r = match f {
        "clashKey" => (|| Ok(json!(clash_key(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?))))(),
        "clashList" => index_of(&raw(args, 0)).and_then(|ix| val(clash_list(&ix))),
        "clashesByTerminal" => arg::<Vec<Clash>>(args, 0).and_then(|l| val(clashes_by_terminal(&l))),
        "pairKeys" => c().map(|c| json!(pair_keys(&c, &*key_fn(args, 1)))),
        "newClashes" => (|| {
            let prev: BTreeSet<String> = arg(args, 0)?;
            val(new_clashes(&prev, &arg::<Vec<Clash>>(args, 1)?, &*key_fn(args, 2)))
        })(),
        "othersOf" => (|| val(others_of(&c()?, &arg::<String>(args, 1)?)))(),
        "relPath" => (|| Ok(json!(rel_path(&arg::<String>(args, 0)?, opt_str(args, 1).as_deref(), &|p| path_key(p, false)))))(),
        "isUnder" => (|| Ok(json!(is_under(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, &|p| path_key(p, false)))))(),
        "summarize" => (|| {
            let (shown, more) = summarize(&arg::<Vec<Value>>(args, 0)?, opt_arg::<usize>(args, 1)?.unwrap_or(TIP_FILES));
            Ok(json!({ "shown": shown, "more": more }))
        })(),
        "addIgnored" => (|| val(add_ignored(&ignored()?, arg(args, 1)?, opt_arg::<usize>(args, 2)?.unwrap_or(MAX_IGNORED))))(),
        "removeIgnored" => (|| val(remove_ignored(&ignored()?, &arg::<String>(args, 1)?)))(),
        "pruneIgnored" => (|| {
            let table = calls_of(&raw(args, 1));
            val(prune_ignored(&ignored()?, &|id| by_first(&table, id).as_bool().unwrap_or(false)))
        })(),
        "parseIgnored" => val(parse_ignored(opt_str(args, 0).as_deref())),
        _ => return None,
    };
    Some(r)
}

fn overlap(f: &str, args: &[Value]) -> Option<R> {
    let co = |i: usize| arg::<Vec<CheckoutChanges>>(args, i);
    let r = match f {
        "intersect" => (|| Ok(json!(intersect(&arg::<Vec<String>>(args, 0)?, &arg::<Vec<String>>(args, 1)?))))(),
        "overlapHits" => co(0).and_then(|c| val(overlap_hits(&c))),
        "rootKey" => arg::<String>(args, 0).map(|p| json!(root_key(&p))),
        "checkoutOf" => (|| val(checkout_of(&arg::<String>(args, 0)?, &co(1)?)))(),
        "whoIsEditing" => (|| val(who_is_editing(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, &arg::<Vec<EditorPane>>(args, 2)?, &co(3)?)))(),
        _ => return None,
    };
    Some(r)
}

fn plan(f: &str, args: &[Value]) -> Option<R> {
    let items = || arg::<Vec<PlanItem>>(args, 0);
    let r = match f {
        "splitLines" => arg::<String>(args, 0).map(|t| json!(split_lines(&t))),
        "parsePlanItems" => arg::<String>(args, 0).and_then(|t| val(parse_plan_items(&t))),
        "nextState" => arg::<PlanState>(args, 0).and_then(|s| val(next_state(s))),
        "toggleItem" => (|| {
            let it = raw(args, 1);
            let line = it.get("line").and_then(Value::as_u64).unwrap_or(0) as usize;
            let state: PlanState = serde_json::from_value(it.get("state").cloned().unwrap_or(Value::Null)).map_err(|e| e.to_string())?;
            val(toggle_item(&arg::<String>(args, 0)?, line, it.get("text").and_then(Value::as_str).unwrap_or(""), state))
        })(),
        "pendingItems" => items().and_then(|i| val(pending_items(&i))),
        "planCounts" => items().map(|i| {
            let (done, total) = plan_counts(&i);
            json!({ "done": done, "total": total })
        }),
        "sortPlanFiles" => arg::<Vec<PlanFile>>(args, 0).and_then(|f| val(sort_plan_files(&f))),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "at_queue" => queue(f, args),
        "at_resume" => resume(f, args, env),
        "at_touches" => touches(f, args),
        "at_clash" => clash(f, args),
        "at_overlap" | "at_who" => overlap(f, args),
        "at_plan" => plan(f, args),
        _ => return super::agent_tools_more::call(module, f, args, env),
    }
    .or_else(|| Some(Err(format!("{module}: unknown fn {f}"))))
}
