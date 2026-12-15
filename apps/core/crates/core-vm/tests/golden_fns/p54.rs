use core_vm::derive::menus::MenuEntry;
use core_vm::derive::rail::RailCluster;
use core_vm::shortcuts::Bindings;
use core_vm::workspace::pane_menus::{pane_context_menu, pane_layout_entries, pane_layout_id, pane_layout_keys, PaneContextCtx, PaneLayoutCtx, PaneLayoutLabels};
use core_vm::workspace::project_sets::{add_set, clean_sets, git_state, pair_key, plan_item, record_day, remove_set, set_layout, suggested_name, GitSummary, LayoutRef, ProjectDays, ProjectSet, ProjectSetItem};
use core_vm::workspace::projects::{drop_mru, filter_projects, landing_tab, project_entries, read_mru, touch_mru, FavoriteDir, MruEntry, ProjectEntry};
use core_vm::workspace::tab_strip::{caret_at, flash_kind, slot_moves, step_slot, strip_slot, tab_move_index, StripItem, TabSignal};
use serde_json::{json, Value};

use super::agent_tools::calls_of;
use super::support::{arg, opt_arg, val, Outcome};

fn lookup(v: Option<&Value>) -> Vec<(Vec<Value>, Value)> {
    v.filter(|v| v.get("$fn").is_some()).map(calls_of).unwrap_or_default()
}

fn by_input(table: &[(Vec<Value>, Value)], input: &[Value]) -> Value {
    table.iter().find(|(i, _)| i.as_slice() == input).map_or(Value::Null, |(_, o)| o.clone())
}

fn by_first(table: &[(Vec<Value>, Value)], first: &str) -> Value {
    table.iter().find(|(i, _)| i.first().and_then(Value::as_str) == Some(first)).map_or(Value::Null, |(_, o)| o.clone())
}

fn num(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn switcher(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "readMru" => val(read_mru(opt_arg::<String>(args, 0).ok()?.as_deref())),
        "touchMru" => (|| val(touch_mru(&arg::<Vec<MruEntry>>(args, 0)?, &arg::<String>(args, 1)?, num(args, 2)?)))(),
        "dropMru" => (|| val(drop_mru(&arg::<Vec<MruEntry>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "projectEntries" => (|| {
            let input = args.first().cloned().unwrap_or(Value::Null);
            let part = |k: &str| input.get(k).cloned().unwrap_or(Value::Array(Vec::new()));
            let clusters: Vec<RailCluster> = serde_json::from_value(part("clusters")).map_err(|e| e.to_string())?;
            let mru: Vec<MruEntry> = serde_json::from_value(part("mru")).map_err(|e| e.to_string())?;
            let favs: Vec<FavoriteDir> = serde_json::from_value(part("favorites")).map_err(|e| e.to_string())?;
            val(project_entries(&clusters, &mru, &favs))
        })(),
        "filterProjects" => (|| {
            let parsed = entries_of(args.first().unwrap_or(&Value::Null))?;
            val(filter_projects(&parsed, &arg::<String>(args, 1)?))
        })(),
        "landingTab" => (|| {
            let keys = arg::<Vec<String>>(args, 0)?;
            let table = lookup(args.get(1));
            val(landing_tab(&keys, |k| by_first(&table, k).as_f64().unwrap_or(0.0)))
        })(),
        _ => return None,
    })
}

fn entries_of(v: &Value) -> Result<Vec<ProjectEntry>, String> {
    let list = v.as_array().ok_or("arg 0: array")?;
    list.iter()
        .map(|e| {
            let s = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let n = |k: &str| e.get(k).and_then(Value::as_f64).unwrap_or(0.0);
            let b = |k: &str| e.get(k).and_then(Value::as_bool).unwrap_or(false);
            let keys = e.get("tabKeys").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
            Ok(ProjectEntry {
                key: s("key"),
                dir: s("dir"),
                name: s("name"),
                branch: e.get("branch").and_then(Value::as_str).map(String::from),
                tabs: n("tabs") as usize,
                tab_keys: keys,
                needs: n("needs") as usize,
                failed: n("failed") as usize,
                live: b("live"),
                active: b("active"),
                favorite: b("favorite"),
                used_at: n("usedAt"),
            })
        })
        .collect()
}

fn sets(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "recordDay" => (|| {
            let days = arg::<ProjectDays>(args, 0)?;
            let (next, changed) = record_day(&days, &arg::<String>(args, 1)?, &arg::<Vec<String>>(args, 2)?);
            Ok(json!({ "days": val(next)?, "changed": changed }))
        })(),
        "pairKey" => (|| Ok(json!(pair_key(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "suggestedName" => arg::<Vec<String>>(args, 0).map(|r| json!(suggested_name(&r))),
        "addSet" => (|| {
            let input = args.get(1).cloned().unwrap_or(Value::Null);
            let name = input.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            let items: Vec<ProjectSetItem> = serde_json::from_value(input.get("items").cloned().unwrap_or(Value::Null)).map_err(|e| e.to_string())?;
            val(add_set(&arg::<Vec<ProjectSet>>(args, 0)?, &name, &items, &arg::<String>(args, 2)?, &arg::<String>(args, 3)?))
        })(),
        "removeSet" => (|| val(remove_set(&arg::<Vec<ProjectSet>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "setLayout" => (|| val(set_layout(&arg::<Vec<ProjectSet>>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, opt_arg::<String>(args, 3)?.as_deref())))(),
        "cleanSets" => val(clean_sets(args.first().unwrap_or(&Value::Null))),
        "gitState" => arg::<GitSummary>(args, 0).and_then(|g| val(git_state(&g))),
        "planItem" => (|| val(plan_item(&arg::<ProjectSetItem>(args, 0)?, &arg::<Vec<LayoutRef>>(args, 1)?)))(),
        _ => return None,
    })
}

fn translate(args: &[Value], i: usize) -> impl Fn(&str, Option<&Value>) -> String {
    let table = lookup(args.get(i));
    move |k: &str, p: Option<&Value>| {
        let mut input = vec![json!(k)];
        if let Some(p) = p {
            input.push(p.clone());
        }
        by_input(&table, &input).as_str().map_or_else(|| k.to_string(), String::from)
    }
}

fn menus(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    let bindings = Bindings::load(None);
    Some(match f {
        "paneContextMenu" => arg::<PaneContextCtx>(args, 0).and_then(|c| val(pane_context_menu(&c, &translate(args, 1)) as Vec<MenuEntry>)),
        "paneLayoutKeys" => val(pane_layout_keys(&bindings, args.first().and_then(Value::as_bool).unwrap_or(false))),
        "paneLayoutEntries" => (|| {
            let mac = args.get(1).and_then(Value::as_bool).unwrap_or(false);
            val(pane_layout_entries(&arg::<PaneLayoutLabels>(args, 0)?, &bindings, mac, &arg::<PaneLayoutCtx>(args, 2)?) as Vec<MenuEntry>)
        })(),
        "paneLayoutId" => arg::<String>(args, 0).map(|id| json!(pane_layout_id(&id).map(|x| x.name()))),
        _ => return None,
    })
}

fn strip(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "stripSlot" => (|| Ok(json!(strip_slot(&arg::<Vec<StripItem>>(args, 0)?, num(args, 1)?))))(),
        "slotMoves" => (|| Ok(json!(slot_moves(&arg::<Vec<String>>(args, 0)?, &arg::<String>(args, 1)?, num(args, 2)? as i64))))(),
        "caretAt" => (|| Ok(json!(caret_at(&arg::<Vec<StripItem>>(args, 0)?, num(args, 1)? as i64, num(args, 2)?))))(),
        "tabMoveIndex" => (|| Ok(json!(tab_move_index(&arg::<Vec<String>>(args, 0)?, &arg::<Vec<String>>(args, 1)?, &arg::<String>(args, 2)?, num(args, 3)? as i64))))(),
        "stepSlot" => (|| Ok(json!(step_slot(&arg::<Vec<String>>(args, 0)?, &arg::<String>(args, 1)?, num(args, 2)? as i64))))(),
        "flashKind" => (|| val(flash_kind(&arg::<TabSignal>(args, 0)?, &arg::<TabSignal>(args, 1)?)))(),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "project_switcher" => switcher(f, args),
        "project_sets" => sets(f, args),
        "layout_pane_menu" | "pane_context_menu" => menus(f, args),
        "tab_strip" => strip(f, args),
        _ => None,
    }
}
