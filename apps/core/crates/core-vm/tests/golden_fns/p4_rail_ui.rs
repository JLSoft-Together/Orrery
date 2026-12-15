use std::collections::BTreeSet;

use core_vm::derive::rail::{project_tone, RailCluster, RailState};
use core_vm::derive::rail_live::LiveRow;
use core_vm::derive::rail_menu::{empty_menu, group_menu, is_menu_key, project_kind_of, project_menu, row_menu, MenuKeyEvent, ProjectMenuCtx, RowMenuCtx};
use core_vm::derive::rail_mode::RailMode;
use core_vm::derive::rail_peek::row_status_of;
use core_vm::derive::rail_ui::collapse::{can_collapse_rail, effective_rail_mode, is_rail_toggle_key, parse_rail_collapsed, KeyEvent};
use core_vm::derive::rail_ui::drag::{drop_target, RailClusterBox, RailDragSource, RailDropSpot};
use core_vm::derive::rail_ui::project::{ago_of, last_active, monogram, run_counts};
use core_vm::derive::rail_ui::reorder::{drop_index, inside_box, line_edge, reorder_slot, section_range, HitBox, SlotBox};
use core_vm::derive::rail_ui::select::{click_select, extend_select, prune_selection, selection_facts, selection_menu, selection_panes, RailSelection, SelRow, SelectMods, SelectionMenuCtx};
use core_vm::derive::rail_ui::text::{chip_head, clip_text, elapsed_parts, row_tool_line, tool_line};
use core_vm::derive::rail_ui::tools::{foot_mode_for, is_tool_row, parse_tools_open, split_tools, tool_detail, toggle_open};
use core_vm::derive::rail_ui::view::{build_sections, filter_cluster, has_agent_work, rail_move_indexes};
use serde_json::{json, Value};

use super::agent_tools::{calls_of, R};
use super::support::{arg, opt_arg, val, Outcome};

type Table = Vec<(Vec<Value>, Value)>;

fn veq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| veq(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| veq(v, w))),
        _ => a == b,
    }
}

fn first_is(table: &Table, first: &Value) -> Value {
    table.iter().find(|(i, _)| i.first().is_some_and(|f| veq(f, first))).map_or(Value::Null, |(_, o)| o.clone())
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
        table.iter().find(|(i, _)| i.len() == input.len() && i.iter().zip(&input).all(|(p, q)| veq(p, q))).and_then(|(_, o)| o.as_str().map(String::from)).unwrap_or_else(|| key.to_string())
    }
}

fn num(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn collapse(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "parseRailCollapsed" => opt_arg::<String>(args, 0).map(|s| json!(parse_rail_collapsed(s.as_deref()))),
        "effectiveRailMode" => (|| val(effective_rail_mode(arg::<RailMode>(args, 0)?, arg::<bool>(args, 1)?)))(),
        "canCollapseRail" => arg::<RailMode>(args, 0).map(|m| json!(can_collapse_rail(m))),
        "isRailToggleKey" => (|| Ok(json!(is_rail_toggle_key(&arg::<KeyEvent>(args, 0)?, arg::<bool>(args, 1)?))))(),
        _ => return None,
    };
    Some(r)
}

fn tools(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "footModeFor" => (|| val(foot_mode_for(num(args, 0)?, arg::<bool>(args, 1)?)))(),
        "isToolRow" => arg::<LiveRow>(args, 0).map(|r| json!(is_tool_row(&r))),
        "toolDetail" => arg::<LiveRow>(args, 0).and_then(|r| val(tool_detail(&r))),
        "splitTools" => (|| {
            let table = table_of(args, 1);
            let row_of = |k: &str| serde_json::from_value::<LiveRow>(first_is(&table, &json!(k))).ok();
            val(split_tools(&arg::<Vec<String>>(args, 0)?, &row_of))
        })(),
        "parseToolsOpen" => opt_arg::<String>(args, 0).and_then(|r| val(parse_tools_open(r.as_deref()))),
        "toggleOpen" => (|| {
            let open: BTreeSet<String> = arg::<Vec<String>>(args, 0)?.into_iter().collect();
            val(toggle_open(&open, &arg::<String>(args, 1)?))
        })(),
        _ => return None,
    };
    Some(r)
}

fn text(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "rowStatusOf" => arg::<RailState>(args, 0).and_then(|s| val(row_status_of(s))),
        "elapsedParts" => num(args, 0).and_then(|ms| val(elapsed_parts(ms))),
        "toolLine" => (|| Ok(json!(tool_line(opt_arg::<String>(args, 0)?.as_deref(), opt_arg::<String>(args, 1)?.as_deref()))))(),
        "clipText" => (|| Ok(json!(clip_text(&arg::<String>(args, 0)?, num(args, 1).map_or(40, |m| m as usize)))))(),
        "chipHead" => (|| {
            let r = args.first().cloned().unwrap_or(Value::Null);
            let state: RailState = serde_json::from_value(r["state"].clone()).map_err(|e| e.to_string())?;
            Ok(json!(chip_head(state, r["tool"].as_str(), &arg::<String>(args, 1)?)))
        })(),
        "rowToolLine" => (|| {
            let r = args.first().cloned().unwrap_or(Value::Null);
            let state: RailState = serde_json::from_value(r["state"].clone()).map_err(|e| e.to_string())?;
            Ok(json!(row_tool_line(state, r["tool"].as_str(), r["waitText"].as_str(), r["stateText"].as_str())))
        })(),
        _ => return None,
    };
    Some(r)
}

fn select(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "clickSelect" => (|| {
            let mods = arg::<SelectMods>(args, 3)?;
            val(click_select(&arg::<RailSelection>(args, 0)?, &arg::<String>(args, 1)?, &arg::<Vec<String>>(args, 2)?, mods, opt_arg::<String>(args, 4)?.as_deref()))
        })(),
        "extendSelect" => (|| val(extend_select(&arg::<RailSelection>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, &arg::<Vec<String>>(args, 3)?)))(),
        "pruneSelection" => (|| {
            let table = table_of(args, 1);
            let exists = |k: &str| first_is(&table, &json!(k)).as_bool().unwrap_or(false);
            val(prune_selection(&arg::<RailSelection>(args, 0)?, &exists))
        })(),
        "selectionPanes" => (|| {
            let (rows, leaves) = (table_of(args, 1), table_of(args, 2));
            let row_of = |k: &str| serde_json::from_value::<SelRow>(first_is(&rows, &json!(k))).ok();
            let leaves_of = |k: &str| serde_json::from_value::<Vec<String>>(first_is(&leaves, &json!(k))).unwrap_or_default();
            val(selection_panes(&arg::<Vec<String>>(args, 0)?, &row_of, &leaves_of))
        })(),
        "selectionFacts" => (|| {
            let tabs = table_of(args, 1);
            let tab_of = |k: &str| {
                let v = first_is(&tabs, &json!(k));
                Some((v.get("key")?.as_str()?.to_string(), v.get("size")?.as_f64()?))
            };
            val(selection_facts(&arg::<Vec<String>>(args, 0)?, &tab_of))
        })(),
        "selectionMenu" => (|| {
            let table = table_of(args, 1);
            let t = |key: &str, p: Option<&Value>, n: Option<f64>| {
                let mut input = vec![json!(key)];
                if let Some(p) = p {
                    input.push(p.clone());
                }
                if let Some(n) = n {
                    input.push(json!(n));
                }
                table.iter().find(|(i, _)| i.len() == input.len() && i.iter().zip(&input).all(|(a, b)| veq(a, b))).and_then(|(_, o)| o.as_str().map(String::from)).unwrap_or_else(|| key.to_string())
            };
            val(selection_menu(&arg::<SelectionMenuCtx>(args, 0)?, &t))
        })(),
        _ => return None,
    };
    Some(r)
}

fn raw_cluster(typed: &RailCluster, raw: &Value) -> Value {
    let keep = |list: &Value, keys: Vec<&str>| Value::Array(list.as_array().map(|a| a.iter().filter(|x| x["key"].as_str().is_some_and(|k| keys.contains(&k))).cloned().collect()).unwrap_or_default());
    let mut out = raw.clone();
    let checkouts: Vec<Value> = typed
        .checkouts
        .iter()
        .filter_map(|k| {
            let rk = raw["checkouts"].as_array()?.iter().find(|c| c["key"].as_str() == Some(k.key.as_str()))?;
            let mut c = rk.clone();
            c["rows"] = keep(&rk["rows"], k.rows.iter().map(|r| r.key.as_str()).collect());
            c["groups"] = keep(&rk["groups"], k.groups.iter().map(|g| g.key.as_str()).collect());
            Some(c)
        })
        .collect();
    out["checkouts"] = Value::Array(checkouts);
    out
}

fn raw_section(list: &[RailCluster], raws: &[Value]) -> Value {
    Value::Array(list.iter().filter_map(|c| raws.iter().find(|r| r["key"].as_str() == Some(c.key.as_str())).map(|r| raw_cluster(c, r))).collect())
}

fn view(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "hasAgentWork" => arg::<RailCluster>(args, 0).map(|c| json!(has_agent_work(&c))),
        "filterCluster" => (|| {
            let hit = filter_cluster(&arg::<RailCluster>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?);
            Ok(hit.map_or(Value::Null, |c| raw_cluster(&c, &args[0])))
        })(),
        "buildSections" => (|| {
            let table = table_of(args, 2);
            let label = |c: &RailCluster| {
                let key = serde_json::to_value(c).map(|v| v["key"].clone()).unwrap_or(Value::Null);
                table.iter().find(|(i, _)| i.first().is_some_and(|f| f.get("key") == Some(&key))).and_then(|(_, o)| o.as_str().map(String::from)).unwrap_or_default()
            };
            let raws = arg::<Vec<Value>>(args, 0)?;
            let out = build_sections(&arg::<Vec<RailCluster>>(args, 0)?, &arg::<String>(args, 1)?, &label);
            Ok(json!({ "agents": raw_section(&out.agents, &raws), "opened": raw_section(&out.opened, &raws), "others": raw_section(&out.others, &raws) }))
        })(),
        "railMoveIndexes" => (|| val(rail_move_indexes(&arg::<Vec<String>>(args, 0)?, &arg::<Vec<String>>(args, 1)?, num(args, 2)? as usize, num(args, 3)? as usize)))(),
        _ => return None,
    };
    Some(r)
}

fn reorder(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "reorderSlot" => (|| {
            let range = opt_arg::<Vec<f64>>(args, 2)?.and_then(|r| (r.len() == 2).then(|| (r[0], r[1])));
            Ok(json!(reorder_slot(&arg::<Vec<SlotBox>>(args, 0)?, num(args, 1)?, range)))
        })(),
        "dropIndex" => (|| val(drop_index(num(args, 0)?, num(args, 1)?)))(),
        "sectionRange" => (|| val(section_range(&arg::<Vec<Value>>(args, 0)?, num(args, 1)? as usize)))(),
        "lineEdge" => (|| val(line_edge(&arg::<Vec<SlotBox>>(args, 0)?, num(args, 1)?, num(args, 2).unwrap_or(3.0))))(),
        "insideBox" => (|| Ok(json!(inside_box(&arg::<HitBox>(args, 0)?, num(args, 1)?, num(args, 2)?))))(),
        _ => return None,
    };
    Some(r)
}

fn project(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "projectTone" => arg::<String>(args, 0).map(|k| json!(project_tone(&k))),
        "monogram" => arg::<String>(args, 0).map(|n| json!(monogram(&n))),
        "runCounts" => arg::<RailCluster>(args, 0).and_then(|c| val(run_counts(&c.checkouts))),
        "lastActive" => arg::<RailCluster>(args, 0).and_then(|c| val(last_active(&c.checkouts))),
        "agoOf" => (|| val(ago_of(num(args, 0)?, num(args, 1)?)))(),
        _ => return None,
    };
    Some(r)
}

fn menus(f: &str, args: &[Value]) -> Option<R> {
    let t_table = |i: usize| table_of(args, i);
    let r = match f {
        "projectMenu" => (|| {
            let table = t_table(1);
            let t = translate(&table);
            val(project_menu(&arg::<ProjectMenuCtx>(args, 0)?, &t))
        })(),
        "rowMenu" => (|| {
            let table = t_table(1);
            let t = translate(&table);
            val(row_menu(&arg::<RowMenuCtx>(args, 0)?, &t))
        })(),
        "groupMenu" => {
            let table = t_table(1);
            let t = translate(&table);
            let folded = args.first().and_then(|c| c["folded"].as_bool()).unwrap_or(false);
            val(group_menu(folded, &t))
        }
        "emptyMenu" => {
            let table = t_table(1);
            let t = translate(&table);
            let c = args.first().cloned().unwrap_or(Value::Null);
            let on = |k: &str| c[k].as_bool().unwrap_or(false);
            val(empty_menu(on("open"), on("any"), on("autoCollapse"), &t))
        }
        "isMenuKey" => arg::<MenuKeyEvent>(args, 0).map(|e| json!(is_menu_key(&e))),
        "projectKindOf" => (|| {
            let kinds: Vec<String> = arg::<Vec<Value>>(args, 0)?.iter().filter_map(|p| p["kind"].as_str().map(String::from)).collect();
            Ok(json!(project_kind_of(&kinds, arg::<bool>(args, 1)?)))
        })(),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "rail_collapse" => collapse(f, args),
        "rail_tools" => tools(f, args),
        "row_text" => text(f, args),
        "rail_select" => select(f, args),
        "rail_drag" => (|| {
            if f != "dropTarget" {
                return None;
            }
            Some((|| {
                let src = arg::<RailDragSource>(args, 0)?;
                val(drop_target(&src, num(args, 1)?, &arg::<Vec<RailClusterBox>>(args, 2)?, &arg::<Vec<RailDropSpot>>(args, 3)?))
            })())
        })(),
        "rail_view" => view(f, args),
        "cluster_reorder" => reorder(f, args),
        "project_row" => project(f, args),
        "rail_menu" => menus(f, args),
        _ => None,
    }
}
