use std::cell::Cell;
use std::collections::BTreeMap;

use core_vm::derive::rail::{RailCluster, RailRow, RailState};
use core_vm::derive::rail_live::{
    attn_kind_of, build_live_rows, clamp_snooze, collapsed_projects, compact_elapsed, detail_of, filter_rows, freeze_layout, is_signal_edge, is_snoozed_at, layout_of,
    needs_layout, needs_of, prune_snoozed, snooze_choices, snooze_until, sort_needs, status_group_of, LayoutSection, LiveExtras, LiveMode, LiveRow,
};
use core_vm::derive::rail_mode::{clamp_rail_width, default_rail_width, next_rail_mode, parse_rail_width, rail_mode_for, rail_width, RailMode};
use core_vm::derive::rail_peek::{is_peek_key, mask_question, open_span_start, peek_content, place_peek, short_cwd, PeekRect, PeekRowInput, PeekSize, PeekSources};
use core_vm::text::fold;
use serde_json::{json, Value};

use super::rail::{arg_num, num, truthy};
use super::support::{arg, opt_arg, val, Env, FnTable, Outcome};

fn pred(args: &[Value], i: usize) -> impl Fn(&str) -> bool {
    let t = FnTable::read(args.get(i));
    move |k: &str| t.as_ref().is_some_and(|t| truthy(&t.get(&[json!(k)])))
}

fn nums(v: &Value) -> BTreeMap<String, f64> {
    v.as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), num(x))).collect()).unwrap_or_default()
}

fn live_build(args: &[Value]) -> Result<Value, String> {
    let raw: Vec<Value> = arg(args, 0)?;
    let clusters: Vec<RailCluster> = raw.iter().map(|c| serde_json::from_value(c.clone())).collect::<Result<_, _>>().map_err(|e| e.to_string())?;
    let live_raw: Vec<&Value> = raw.iter().filter(|c| truthy(&c["live"])).collect();
    let raw_rows: Vec<Value> = live_raw
        .iter()
        .flat_map(|c| c["checkouts"].as_array().cloned().unwrap_or_default())
        .flat_map(|k| k["rows"].as_array().cloned().unwrap_or_default())
        .collect();
    let extras_t = FnTable::read(args.get(1));
    let tone_t = FnTable::read(args.get(2));
    let row_at = Cell::new(0usize);
    let cluster_at = Cell::new(0usize);
    let extras_of = |_: &RailRow| {
        let i = row_at.get();
        row_at.set(i + 1);
        let v = extras_t.as_ref().map_or(Value::Null, |t| t.get(&[raw_rows.get(i).cloned().unwrap_or(Value::Null)]));
        serde_json::from_value::<LiveExtras>(v).unwrap_or_default()
    };
    let tone_of = |_: &RailCluster| {
        let i = cluster_at.get();
        cluster_at.set(i + 1);
        tone_t.as_ref().map_or(f64::NAN, |t| num(&t.get(&[live_raw.get(i).map_or(Value::Null, |v| (*v).clone())])))
    };
    val(build_live_rows(&clusters, &extras_of, &tone_of))
}

fn str_arg(args: &[Value], i: usize) -> Option<String> {
    args.get(i).and_then(Value::as_str).map(str::to_string)
}

pub fn live(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "attnKindOf" => val(attn_kind_of(arg(args, 0)?, str_arg(args, 1).as_deref())),
            "statusGroupOf" => val(status_group_of(arg(args, 0)?)),
            "sortNeeds" => val(sort_needs(&arg::<Vec<LiveRow>>(args, 0)?)),
            "needsOf" => val(needs_of(&arg::<Vec<LiveRow>>(args, 0)?, &pred(args, 1))),
            "snoozeChoices" => val(snooze_choices(arg(args, 0)?)),
            "clampSnooze" => val(clamp_snooze(arg(args, 0)?, arg_num(args, 1))),
            "snoozeUntil" => val(snooze_until(arg(args, 0)?, arg_num(args, 1), arg_num(args, 2))),
            "isSnoozedAt" => val(is_snoozed_at(&nums(&args[0]), &arg::<String>(args, 1)?, arg_num(args, 2))),
            "pruneSnoozed" => {
                let alive_t = FnTable::read(args.get(2));
                let alive = |k: &str| alive_t.as_ref().is_some_and(|t| truthy(&t.get(&[json!(k)])));
                val(prune_snoozed(&nums(&args[0]), arg_num(args, 1), alive_t.is_some().then_some(&alive as &dyn Fn(&str) -> bool)))
            }
            "buildLiveRows" => live_build(args),
            "detailOf" => {
                let r = args.first().cloned().unwrap_or(Value::Null);
                let s = |k: &str| r.get(k).and_then(Value::as_str).map(str::to_string);
                let state: RailState = serde_json::from_value(r["state"].clone()).map_err(|e| e.to_string())?;
                val(detail_of(state, s("tool").as_deref(), s("waitText").as_deref(), s("stateText").as_deref()))
            }
            "compactElapsed" => val(compact_elapsed(arg_num(args, 0))),
            "layoutOf" => {
                let mode: LiveMode = arg(args, 1)?;
                val(layout_of(&arg::<Vec<LiveRow>>(args, 0)?, mode, &arg::<Vec<String>>(args, 2)?))
            }
            "needsLayout" => val(needs_layout(&arg::<Vec<LiveRow>>(args, 0)?)),
            "freezeLayout" => {
                let prev: Option<Vec<LayoutSection>> = opt_arg(args, 0)?;
                val(freeze_layout(prev.as_deref(), &arg::<Vec<LayoutSection>>(args, 1)?, args.get(2).is_some_and(truthy)))
            }
            "collapsedProjects" => val(collapsed_projects(&arg::<Vec<LiveRow>>(args, 0)?, &arg::<Vec<String>>(args, 1)?, &pred(args, 2))),
            "isSignalEdge" => val(is_signal_edge(opt_arg(args, 0)?, arg(args, 1)?)),
            "foldText" => val(fold(&arg::<String>(args, 0)?)),
            "filterRows" => val(filter_rows(&arg::<Vec<LiveRow>>(args, 0)?, &arg::<String>(args, 1)?)),
            _ => Err(format!("unknown fn {f}")),
        }
    };
    if f == "buildLiveRows" {
        return Some(run());
    }
    Some(run().map(|mut out| {
        restore_src(&mut out, args.first());
        out
    }))
}

fn restore_src(out: &mut Value, input: Option<&Value>) {
    let Some(rows) = input.and_then(Value::as_array) else { return };
    let src: BTreeMap<String, Value> = rows.iter().filter_map(|r| Some((r.get("key")?.as_str()?.to_string(), r.get("src")?.clone()))).collect();
    fn walk(v: &mut Value, src: &BTreeMap<String, Value>) {
        match v {
            Value::Array(a) => a.iter_mut().for_each(|x| walk(x, src)),
            Value::Object(o) => {
                if let (Some(k), true) = (o.get("key").and_then(Value::as_str).map(str::to_string), o.contains_key("src")) {
                    if let Some(s) = src.get(&k) {
                        o.insert("src".into(), s.clone());
                    }
                }
                o.values_mut().for_each(|x| walk(x, src));
            }
            _ => {}
        }
    }
    walk(out, &src);
}

pub fn peek(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "isPeekKey" => {
                let e = args.first().cloned().unwrap_or(Value::Null);
                let b = |k: &str| e.get(k).is_some_and(truthy);
                val(is_peek_key(e.get("key").and_then(Value::as_str).unwrap_or(""), b("altKey"), b("ctrlKey"), b("metaKey"), b("shiftKey")))
            }
            "placePeek" => val(place_peek(arg::<PeekRect>(args, 0)?, arg::<PeekSize>(args, 1)?, arg::<PeekSize>(args, 2)?)),
            "shortCwd" => val(short_cwd(str_arg(args, 0).as_deref())),
            "maskQuestion" => val(mask_question(str_arg(args, 0).as_deref(), &arg::<String>(args, 1)?)),
            "openSpanStart" => {
                let spans: Vec<Value> = arg(args, 0)?;
                let pairs: Vec<(&str, Option<&str>)> = spans.iter().map(|s| (s["start"].as_str().unwrap_or(""), s.get("end").and_then(Value::as_str))).collect();
                val(open_span_start(pairs))
            }
            "peekContent" => val(peek_content(&arg::<PeekRowInput>(args, 0)?, &arg::<PeekSources>(args, 1)?, &arg::<String>(args, 2)?)),
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

pub fn mode(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "railModeFor" => val(rail_mode_for(arg_num(args, 0))),
            "nextRailMode" => val(next_rail_mode(arg::<RailMode>(args, 0)?, arg_num(args, 1))),
            "defaultRailWidth" => val(default_rail_width(arg_num(args, 0))),
            "clampRailWidth" => val(clamp_rail_width(arg_num(args, 0))),
            "parseRailWidth" => val(parse_rail_width(str_arg(args, 0).as_deref())),
            "railWidth" => {
                let custom = args.get(2).filter(|v| !v.is_null()).map(num);
                val(rail_width(arg::<RailMode>(args, 0)?, arg_num(args, 1), custom))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}
