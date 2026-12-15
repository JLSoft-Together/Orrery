use std::collections::BTreeMap;

use core_store::extra::{PlanLimits, ToolSpan};
use core_vm::accounts::view::AccountInfo;
use core_vm::derive::board::{board_focus_target, clip_status, clock_label, column_template, done_row, file_action, is_strip, lane_sessions, parse_group_by, sort_done, split_done, DoneRow, DoneSource, LaneSource};
use core_vm::derive::cli_version::{any_outdated, cli_rows, compare_versions, doctor_command, update_command, CliRow, CliVersions};
use core_vm::derive::menus::{canvas_menu, card_action_of, card_menu, node_menu, peer_target, CanvasMenuState, CardMenuState, NodeMenuState};
use core_vm::derive::orbit::{meter_state, newest_turn_after, orbit_dots, orbit_entries, orbit_tone, turn_summary, SubLike, TurnCandidate};
use core_vm::derive::phone_chip::{phone_chip, push_muted, recent_blocks, GuardBlock, PhoneChip, PhoneStatus};
use core_vm::derive::provider::{badge_of, codex_mode, context_pct_of, effort_label, is_codex, is_deepseek, model_label, ContextSource};
use core_vm::derive::quota::{account_quota_rows, has_quota_data, quota_agents, reset_relative, show_account_rows, to_limits_by_home, AccountQuotaRow, RelativeUnits};
use core_vm::derive::quota_eta::{burn_label, eta_summary_of, forecast_full_at, push_sample, summarize_eta, window_eta, EtaInput, QuotaSample, WindowEta};
use core_vm::menu_queue::{build_menu_toast_payload, item_for_answer, next_in_queue, parse_menu_toast_action, MenuToastRow};
use core_vm::derive::inbox_answer::AnswerMenu;
use core_vm::nav::{clean_recent, clean_spots, merge_edit, push_recent, same_path, snippet, toggle_spot, trail_leave, trail_step, trail_visit, NoteSpot, RecentFile, Spot, Trail};
use core_vm::sys_sample::{gb_label, group_slots, parse_sample, slot_cap, slot_level, slot_pct, slot_tip, sys_changed, sys_level, sys_pct, sys_tips, SlotProject, SysSample};
use serde_json::{json, Value};

use super::agent_tools::{calls_of, R};
use super::support::{arg, opt_arg, val, Env};

type Table = Vec<(Vec<Value>, Value)>;

fn veq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| veq(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| veq(v, w))),
        _ => a == b,
    }
}

fn lookup(table: &Table, input: &[Value]) -> Option<Value> {
    table.iter().find(|(i, _)| i.len() == input.len() && i.iter().zip(input).all(|(p, q)| veq(p, q))).map(|(_, o)| o.clone())
}

fn table_of(args: &[Value], i: usize) -> Table {
    args.get(i).map(calls_of).unwrap_or_default()
}

fn translate(table: &Table) -> impl Fn(&str, Option<&Value>) -> String + '_ {
    move |key: &str, a: Option<&Value>| {
        let mut input = vec![json!(key)];
        if let Some(a) = a {
            input.push(a.clone());
        }
        lookup(table, &input).and_then(|v| v.as_str().map(String::from)).unwrap_or_else(|| key.to_string())
    }
}

fn num(args: &[Value], i: usize) -> Result<f64, String> {
    match args.get(i) {
        Some(Value::Number(n)) => n.as_f64().ok_or_else(|| format!("arg {i}")),
        Some(Value::Object(o)) if o.get("$num").is_some() => Ok(f64::NAN),
        _ => Err(format!("arg {i}: number")),
    }
}

fn opt_num(args: &[Value], i: usize) -> Option<f64> {
    num(args, i).ok()
}

fn fix_nan(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.retain(|_, x| !x.get("usedPct").is_some_and(|u| u.get("$num").is_some()));
            o.values_mut().for_each(fix_nan);
        }
        Value::Array(a) => a.iter_mut().for_each(fix_nan),
        _ => {}
    }
}

fn limits(args: &[Value], i: usize) -> Result<Option<PlanLimits>, String> {
    let mut v = args.get(i).cloned().unwrap_or(Value::Null);
    fix_nan(&mut v);
    if v.is_null() {
        return Ok(None);
    }
    serde_json::from_value(v).map(Some).map_err(|e| e.to_string())
}

fn icon_marks(v: &mut Value) {
    match v {
        Value::Object(o) => {
            if o.get("icon").is_some_and(Value::is_string) {
                o.insert("icon".into(), json!({ "$fn": "" }));
            }
            o.values_mut().for_each(icon_marks);
        }
        Value::Array(a) => a.iter_mut().for_each(icon_marks),
        _ => {}
    }
}

fn marked(v: Value) -> Value {
    let mut v = v;
    icon_marks(&mut v);
    v
}

fn board(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let r = match f {
        "fileAction" => (|| val(file_action(&arg::<Vec<ToolSpan>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref())))(),
        "isStrip" => (|| Ok(json!(is_strip(num(args, 0)? as usize, arg::<bool>(args, 1)?))))(),
        "columnTemplate" => (|| Ok(json!(column_template(&arg::<Vec<bool>>(args, 0)?, opt_num(args, 1).unwrap_or(40.0)))))(),
        "clockLabel" => num(args, 0).map(|ms| json!(clock_label(ms, env.offset_min(ms as i64)))),
        "doneRow" => (|| {
            let t = arg::<DoneSource>(args, 0)?;
            let at = t.ended_at.as_deref().or(t.last_activity_at.as_deref()).map_or(f64::NAN, core_vm::entities::parse_ms);
            let off = if at.is_finite() { env.offset_min(at as i64) } else { 0 };
            val(done_row(&t, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, off))
        })(),
        "sortDone" => arg::<Vec<DoneRow>>(args, 0).and_then(|r| val(sort_done(&r))),
        "splitDone" => (|| val(split_done(&arg::<Vec<Value>>(args, 0)?, arg::<bool>(args, 1)?, opt_num(args, 2).map_or(3, |l| l as usize))))(),
        "parseGroupBy" => opt_arg::<String>(args, 0).map(|s| json!(parse_group_by(s.as_deref()))),
        "laneSessions" => (|| val(lane_sessions(&arg::<Vec<LaneSource>>(args, 0)?, arg::<String>(args, 1)? == "agent")))(),
        "clipStatus" => (|| Ok(json!(clip_status(&arg::<String>(args, 0)?, opt_num(args, 1).map_or(40, |m| m as usize)))))(),
        "boardFocusTarget" => (|| Ok(json!(board_focus_target(&arg::<Vec<String>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref()))))(),
        _ => return None,
    };
    Some(r)
}

#[derive(serde::Deserialize)]
struct IdStatus {
    id: String,
    status: core_store::model::AgentStatus,
}

fn pane(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "liveSubagents" => (|| {
            let raw = args.first().and_then(Value::as_array).cloned().unwrap_or_default();
            let list = opt_arg::<Vec<SubLike>>(args, 0)?.unwrap_or_default();
            let live = core_vm::derive::orbit::live_subagents(&list);
            let ids: Vec<&str> = live.iter().map(|a| a.id.as_str()).collect();
            Ok(Value::Array(raw.into_iter().filter(|r| r["id"].as_str().is_some_and(|i| ids.contains(&i))).collect()))
        })(),
        "orbitEntries" => (|| val(orbit_entries(&opt_arg::<Vec<SubLike>>(args, 0)?.unwrap_or_default())))(),
        "orbitDots" => (|| val(orbit_dots(&arg::<Vec<IdStatus>>(args, 0)?.into_iter().map(|e| (e.id, e.status)).collect::<Vec<_>>())))(),
        "orbitTone" => (|| val(orbit_tone(&arg::<Vec<IdStatus2>>(args, 0)?.into_iter().map(|e| e.status).collect::<Vec<_>>())))(),
        "meterState" => val(meter_state(opt_num(args, 0), opt_num(args, 1))),
        "turnSummary" => arg::<Vec<Value>>(args, 0).and_then(|f| val(turn_summary(&f))),
        "newestTurnAfter" => (|| {
            let raw = arg::<Vec<Value>>(args, 0)?;
            let list = arg::<Vec<TurnCandidate>>(args, 0)?;
            let hit = newest_turn_after(&list, num(args, 1)?, opt_num(args, 2).unwrap_or(2000.0));
            Ok(hit.and_then(|h| raw.into_iter().find(|r| r["id"].as_str() == Some(h.id.as_str()))).unwrap_or(Value::Null))
        })(),
        _ => return None,
    };
    Some(r)
}

#[derive(serde::Deserialize)]
struct IdStatus2 {
    status: core_store::model::AgentStatus,
}

fn quota(module: &str, f: &str, args: &[Value]) -> Option<R> {
    let r = match (module, f) {
        ("quota_bar", "quotaAgents") => (|| {
            let (claude, codex) = (limits(args, 0)?, limits(args, 1)?);
            let table = table_of(args, 3);
            let full = |a: core_vm::derive::quota::QuotaAgentId, k: core_vm::derive::quota::QuotaKey, r: Option<f64>| {
                lookup(&table, &[json!(a.as_str()), json!(k.as_str()), r.map_or(Value::Null, |x| json!(x))]).and_then(|v| v.as_f64())
            };
            let has_fn = args.get(3).is_some_and(|v| v.get("$fn").is_some());
            val(quota_agents(claude.as_ref(), codex.as_ref(), num(args, 2)?, has_fn.then_some(&full as _)))
        })(),
        ("quota_bar", "resetRelative") => (|| Ok(json!(reset_relative(opt_num(args, 0), num(args, 1)?, &arg::<RelativeUnits>(args, 2)?))))(),
        ("quota_eta", "windowEta") => (|| val(window_eta(&arg::<Vec<QuotaSample>>(args, 0)?, num(args, 1)?, opt_num(args, 2))))(),
        ("quota_eta", "summarizeEta") => (|| val(summarize_eta(&arg::<Vec<Option<WindowEta>>>(args, 0)?)))(),
        ("quota_eta", "etaSummaryOf") => (|| val(eta_summary_of(opt_arg::<EtaInput>(args, 0)?.as_ref(), opt_arg::<EtaInput>(args, 1)?.as_ref(), num(args, 2)?)))(),
        ("quota_eta", "burnLabel") => num(args, 0).map(|p| json!(burn_label(p))),
        ("quota_forecast", "pushSample") => (|| val(push_sample(&arg::<Vec<QuotaSample>>(args, 0)?, num(args, 1)?, num(args, 2)?)))(),
        ("quota_forecast", "forecastFullAt") => (|| val(forecast_full_at(&arg::<Vec<QuotaSample>>(args, 0)?, num(args, 1)?, opt_num(args, 2))))(),
        ("account_quota", "accountQuotaRows") => (|| {
            let by = opt_arg::<BTreeMap<String, PlanLimits>>(args, 0)?;
            val(account_quota_rows(by.as_ref(), &arg::<Vec<AccountInfo>>(args, 1)?, num(args, 2)?))
        })(),
        ("account_quota", "toLimitsByHome") => opt_arg::<BTreeMap<String, PlanLimits>>(args, 0).and_then(|by| val(to_limits_by_home(by.as_ref()))),
        ("account_quota", "showAccountRows") => arg::<Vec<AccountQuotaRow>>(args, 0).map(|r| json!(show_account_rows(&r))),
        ("account_quota", "hasQuotaData") => arg::<AccountQuotaRow>(args, 0).map(|r| json!(has_quota_data(&r))),
        _ => return None,
    };
    Some(r)
}

fn phone(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "phoneChip" => (|| val(phone_chip(opt_arg::<PhoneStatus>(args, 0)?.as_ref(), &arg::<Vec<GuardBlock>>(args, 1)?, num(args, 2)?)))(),
        "pushMuted" => arg::<PhoneChip>(args, 0).map(|c| json!(push_muted(&c))),
        "recentBlocks" => (|| {
            let blocks = arg::<Vec<GuardBlock>>(args, 0)?;
            let raw = arg::<Vec<Value>>(args, 0)?;
            let hits = recent_blocks(&blocks, num(args, 1)?);
            Ok(Value::Array(hits.iter().filter_map(|h| blocks.iter().position(|b| std::ptr::eq(b, *h)).map(|i| raw[i].clone())).collect()))
        })(),
        _ => return None,
    };
    Some(r)
}

fn cli(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "compareVersions" => (|| Ok(json!(compare_versions(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "cliRows" => opt_arg::<CliVersions>(args, 0).and_then(|v| val(cli_rows(v.as_ref()))),
        "anyOutdated" => arg::<Vec<CliRow>>(args, 0).map(|r| json!(any_outdated(&r))),
        "updateCommand" => arg::<String>(args, 0).map(|i| json!(update_command(&i))),
        "doctorCommand" => arg::<String>(args, 0).map(|i| json!(doctor_command(&i))),
        _ => return None,
    };
    Some(r)
}

fn menu_toast(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "buildMenuToastPayload" => (|| {
            let input = args.first().cloned().unwrap_or(Value::Null);
            let rows: Vec<MenuToastRow> = serde_json::from_value(input["rows"].clone()).map_err(|e| e.to_string())?;
            let s = |k: &str| input[k].as_str().unwrap_or("").to_string();
            val(build_menu_toast_payload(input["enabled"].as_bool().unwrap_or(false), &s("open"), &s("dismiss"), &rows))
        })(),
        "parseMenuToastAction" => val(parse_menu_toast_action(args.first().unwrap_or(&Value::Null))),
        "itemForAnswer" => (|| {
            let raw = args.first().cloned().unwrap_or(Value::Null);
            let menu = arg::<AnswerMenu>(args, 0)?;
            let action = args.get(2).cloned().unwrap_or(Value::Null);
            let hit = item_for_answer(&menu, &arg::<String>(args, 1)?, action["sig"].as_str().unwrap_or(""), action["index"].as_i64().unwrap_or(-1));
            Ok(hit.and_then(|h| raw["items"].as_array()?.iter().find(|i| i["index"].as_i64() == Some(h.index)).cloned()).unwrap_or(Value::Null))
        })(),
        "nextInQueue" => (|| Ok(json!(next_in_queue(&arg::<Vec<String>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref()))))(),
        _ => return None,
    };
    Some(r)
}

fn nav(f: &str, args: &[Value]) -> Option<R> {
    let cap = |i: usize, d: usize| opt_num(args, i).map_or(d, |c| c as usize);
    let r = match f {
        "samePath" => (|| Ok(json!(same_path(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "snippet" => arg::<String>(args, 0).map(|s| json!(snippet(&s))),
        "pushRecent" => (|| val(push_recent(&arg::<Vec<RecentFile>>(args, 0)?, arg::<RecentFile>(args, 1)?, cap(2, 50))))(),
        "toggleSpot" => (|| val(toggle_spot(&arg::<Vec<NoteSpot>>(args, 0)?, arg::<NoteSpot>(args, 1)?, cap(2, 300))))(),
        "mergeEdit" => (|| val(merge_edit(&arg::<Vec<NoteSpot>>(args, 0)?, arg::<NoteSpot>(args, 1)?, cap(2, 50))))(),
        "trailVisit" => (|| val(trail_visit(&arg::<Trail>(args, 0)?, arg::<Spot>(args, 1)?, cap(2, 100))))(),
        "trailLeave" => (|| val(trail_leave(&arg::<Trail>(args, 0)?, arg::<Spot>(args, 1)?, arg::<bool>(args, 2)?, cap(3, 100))))(),
        "trailStep" => (|| val(trail_step(&arg::<Trail>(args, 0)?, num(args, 1)? as i32)))(),
        "cleanSpots" => Ok(val(clean_spots(args.first().unwrap_or(&Value::Null), cap(1, 300))).unwrap_or(Value::Null)),
        "cleanRecent" => val(clean_recent(args.first().unwrap_or(&Value::Null))),
        _ => return None,
    };
    Some(r)
}

fn sys(module: &str, f: &str, args: &[Value]) -> Option<R> {
    let r = match (module, f) {
        ("sys_format", "parseSample") => val(parse_sample(args.first().unwrap_or(&Value::Null))),
        ("sys_format", "sysPct") => val(sys_pct(opt_num(args, 0))),
        ("sys_format", "sysLevel") => val(sys_level(opt_num(args, 0))),
        ("sys_format", "sysChanged") => (|| Ok(json!(sys_changed(opt_arg::<SysSample>(args, 0)?.as_ref(), &arg::<SysSample>(args, 1)?))))(),
        ("sys_format", "gbLabel") => (|| Ok(json!(gb_label(num(args, 0)?, &arg::<String>(args, 1)?))))(),
        ("sys_format", "sysTips") => (|| {
            let table = table_of(args, 2);
            let t = translate(&table);
            val(sys_tips(&arg::<SysSample>(args, 0)?, &arg::<String>(args, 1)?, &|k: &str, p: &Value| t(k, Some(p))))
        })(),
        ("sys_slots", "slotCap") => (|| Ok(json!(slot_cap(num(args, 0)?, num(args, 1)?))))(),
        ("sys_slots", "slotPct") => (|| Ok(json!(slot_pct(num(args, 0)?, num(args, 1)?))))(),
        ("sys_slots", "slotLevel") => (|| val(slot_level(num(args, 0)?, num(args, 1)?)))(),
        ("sys_slots", "groupSlots") => arg::<Vec<String>>(args, 0).and_then(|n| val(group_slots(&n))),
        ("sys_slots", "slotTip") => (|| Ok(json!(slot_tip(num(args, 0)?, num(args, 1)?, &arg::<Vec<SlotProject>>(args, 2)?))))(),
        _ => return None,
    };
    Some(r)
}

fn provider(module: &str, f: &str, args: &[Value]) -> Option<R> {
    let prov = |i: usize| opt_arg::<ContextSource>(args, i).map(|c| c.unwrap_or_default().provider);
    let r = match (module, f) {
        ("model_lib", "modelLabel") => (|| {
            let names = opt_arg::<BTreeMap<String, String>>(args, 2)?.unwrap_or_default();
            Ok(json!(model_label(opt_arg::<String>(args, 0)?.as_deref(), opt_num(args, 1), &names)))
        })(),
        ("model_lib", "effortLabel") => (|| {
            let table = table_of(args, 1);
            let t = translate(&table);
            Ok(json!(effort_label(opt_arg::<String>(args, 0)?.as_deref(), &|k: &str| t(k, None))))
        })(),
        ("provider_lib", "isCodex") => prov(0).map(|p| json!(is_codex(p))),
        ("provider_lib", "isDeepseek") => prov(0).map(|p| json!(is_deepseek(p))),
        ("provider_lib", "badgeOf") => prov(0).and_then(|p| val(badge_of(p))),
        ("provider_lib", "contextPctOf") => arg::<ContextSource>(args, 0).map(|c| json!(context_pct_of(&c))),
        ("provider_lib", "codexMode") => opt_arg::<String>(args, 0).map(|m| json!(codex_mode(m.as_deref()))),
        _ => return None,
    };
    Some(r)
}

fn menus(module: &str, f: &str, args: &[Value]) -> Option<R> {
    let mac = args.get(2).and_then(Value::as_bool).unwrap_or(false);
    let r = match (module, f) {
        ("card_menu", "cardActionOf") => arg::<String>(args, 0).map(|i| json!(card_action_of(&i))),
        ("card_menu", "cardMenu") => (|| {
            let table = table_of(args, 1);
            let t = translate(&table);
            let m = card_menu(&arg::<CardMenuState>(args, 0)?, &t, &arg::<Vec<String>>(args, 2)?, false);
            Ok(marked(json!({ "head": m.head, "tail": m.tail })))
        })(),
        ("map_menu", "nodeMenu") => (|| {
            let table = table_of(args, 1);
            let t = translate(&table);
            val(node_menu(&arg::<NodeMenuState>(args, 0)?, &t, mac)).map(marked)
        })(),
        ("map_menu", "canvasMenu") => (|| {
            let table = table_of(args, 1);
            let t = translate(&table);
            val(canvas_menu(&arg::<CanvasMenuState>(args, 0)?, &t, mac)).map(marked)
        })(),
        ("map_menu", "peerTarget") => arg::<String>(args, 0).map(|i| json!(peer_target(&i))),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> super::support::Outcome {
    match module {
        "board_lib" => board(f, args, env),
        "pane_v93" => pane(f, args),
        "quota_bar" | "quota_eta" | "quota_forecast" | "account_quota" => quota(module, f, args),
        "phone_chip" => phone(f, args),
        "cli_version" => cli(f, args),
        "menu_toast" | "menu_queue_lib" => menu_toast(f, args),
        "nav_lib" => nav(f, args),
        "sys_format" | "sys_slots" => sys(module, f, args),
        "model_lib" | "provider_lib" => provider(module, f, args),
        "card_menu" | "map_menu" => menus(module, f, args),
        _ => None,
    }
}
