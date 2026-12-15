use core_vm::checks::{check_options, group_errors, ScriptsResult};
use core_vm::derive::menus::MenuEntry;
use core_vm::derive::rail::RailCluster;
use core_vm::file_links::hover::{file_label, git_pill, is_secret_path, line_window, place_popover, unavailable_of, window_start, WINDOW_ROWS};
use core_vm::shortcuts::Bindings;
use core_vm::workspace::drop_compass::{compass_center, compass_tiles, compass_zone_at, drop_fit, tile_at, zone_rect, Box4, CompassZone, DropSize, COMPASS_GAP, COMPASS_TILE, DROP_GAP};
use core_vm::workspace::explorer_pin::{clamp_explorer_width, drag_width, fit_pinned_width, fits_push, parse_explorer_width, pinned_room};
use core_vm::workspace::focus::{parse_focus, serialize_focus, set_focus};
use core_vm::workspace::head_actions::{demoted_keys, menu_keys, pinned_available, pinned_hidden, pinned_limit, pinned_shown, HeadActionCtx};
use core_vm::workspace::keys::{history_key, mark_key_action, pick_element_key, workspace_action, KeyEnv, KeyEvent};
use core_vm::workspace::launch::{launch_agents, launch_resumables, step_index, LaunchTerm};
use core_vm::workspace::layout::Rect;
use core_vm::workspace::overview::{match_cards, move_grid, next_query, overview_state, settle, sort_cards, start_index, step_match, tail_lines, typed_char, CardText, GridDir, OverviewState, TypedKey};
use core_vm::workspace::pane_state::{boot_done, should_boot};
use core_vm::workspace::stage_list::stage_list;
use core_vm::workspace::tab_menu::{move_target_of, tab_menu, TabMenuCtx};
use core_vm::workspace::templates::{choose_for, clean_defaults, clean_template, clean_templates, is_model_id, launch_options_of, template_args_preview, LaunchTemplate, ProjectDefaults};
use serde_json::{json, Value};

use super::agent_tools::calls_of;
use super::support::{arg, opt_arg, val, Outcome};

fn f(args: &[Value], i: usize) -> Result<f64, String> {
    let v = args.get(i);
    if let Some(s) = v.and_then(|v| v.get("$num")).and_then(Value::as_str) {
        return match s {
            "NaN" => Ok(f64::NAN),
            "Infinity" => Ok(f64::INFINITY),
            "-Infinity" => Ok(f64::NEG_INFINITY),
            _ => Err(format!("arg {i}: $num")),
        };
    }
    v.and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn flag(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

fn first(args: &[Value]) -> &Value {
    args.first().unwrap_or(&Value::Null)
}

fn lookup(v: Option<&Value>) -> Vec<(Vec<Value>, Value)> {
    v.filter(|v| v.get("$fn").is_some()).map(calls_of).unwrap_or_default()
}

fn by_input(table: &[(Vec<Value>, Value)], input: &[Value]) -> Value {
    table.iter().find(|(i, _)| i.as_slice() == input).map_or(Value::Null, |(_, o)| o.clone())
}

fn by_first(table: &[(Vec<Value>, Value)], first: &str) -> Value {
    table.iter().find(|(i, _)| i.first().and_then(Value::as_str) == Some(first)).map_or(Value::Null, |(_, o)| o.clone())
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort_by(|a, b| core_vm::collate::locale_compare(&format!("{a:?}"), &format!("{b:?}")));
    v
}

fn rect(args: &[Value], i: usize) -> Result<Rect, String> {
    arg::<Rect>(args, i)
}

fn stage(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "stageList" => (|| {
            let clusters = arg::<Vec<RailCluster>>(args, 0)?;
            let table = lookup(args.get(1));
            let keys = |tab: &str| by_first(&table, tab).as_array().map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
            val(stage_list(&clusters, &keys))
        })(),
        "parseFocus" => opt_arg::<String>(args, 0).and_then(|r| val(sorted(parse_focus(r.as_deref())))),
        "setFocus" => (|| val(sorted(set_focus(&arg::<Vec<String>>(args, 0)?, &arg::<String>(args, 1)?, flag(args, 2), &arg::<Vec<String>>(args, 3)?))))(),
        "serializeFocus" => arg::<Vec<String>>(args, 0).map(|s| json!(serialize_focus(&s))),
        _ => return None,
    })
}

fn overview(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "overviewState" => arg::<String>(args, 0).and_then(|s| val(overview_state(&s))),
        "sortCards" => (|| {
            let cards = arg::<Vec<Value>>(args, 0)?;
            let state = |c: &Value| serde_json::from_value::<OverviewState>(c.get("state").cloned().unwrap_or(Value::Null)).unwrap_or(OverviewState::Idle);
            val(sort_cards(&cards, state))
        })(),
        "tailLines" => (|| val(tail_lines(&arg::<String>(args, 0)?, opt_arg::<usize>(args, 1)?.unwrap_or(3))))(),
        "matchCards" => (|| val(match_cards(&arg::<Vec<CardText>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "stepMatch" => (|| Ok(json!(step_match(&arg::<Vec<bool>>(args, 0)?, f(args, 1)? as i64, f(args, 2)? as i64))))(),
        "settle" => (|| Ok(json!(settle(&arg::<Vec<bool>>(args, 0)?, f(args, 1)? as i64))))(),
        "moveGrid" => (|| Ok(json!(move_grid(&arg::<Vec<bool>>(args, 0)?, f(args, 1)? as i64, arg::<GridDir>(args, 2)?, f(args, 3)? as i64))))(),
        "startIndex" => (|| Ok(json!(start_index(&arg::<Vec<String>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref(), opt_arg::<String>(args, 2)?.as_deref(), f(args, 3)? as i64))))(),
        "typedChar" => arg::<TypedKey>(args, 0).and_then(|e| val(typed_char(&e))),
        "nextQuery" => (|| val(next_query(&arg::<String>(args, 0)?, &arg::<TypedKey>(args, 1)?)))(),
        "pinnedAvailable" => arg::<HeadActionCtx>(args, 0).and_then(|c| val(pinned_available(&c))),
        "pinnedLimit" => opt_arg::<f64>(args, 0).map(|w| json!(pinned_limit(w))),
        "pinnedShown" => (|| val(pinned_shown(&arg::<HeadActionCtx>(args, 0)?, opt_arg::<f64>(args, 1)?)))(),
        "pinnedHidden" => (|| val(pinned_hidden(&arg::<HeadActionCtx>(args, 0)?, opt_arg::<f64>(args, 1)?)))(),
        "demotedKeys" => arg::<HeadActionCtx>(args, 0).and_then(|c| val(demoted_keys(c.agent, c.phone))),
        "menuKeys" => (|| val(menu_keys(&arg::<HeadActionCtx>(args, 0)?, opt_arg::<f64>(args, 1)?)))(),
        "bootDone" => arg::<Vec<String>>(args, 0).map(|l| json!(boot_done(&l))),
        "shouldBoot" => Ok(json!(should_boot(first(args).get("spawn").and_then(|s| s.get("preset")).and_then(Value::as_str)))),
        _ => return None,
    })
}

fn geometry(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    let tile = |i| opt_arg::<f64>(args, i).map(|v| v.unwrap_or(COMPASS_TILE));
    let gap = |i| opt_arg::<f64>(args, i).map(|v| v.unwrap_or(COMPASS_GAP));
    Some(match f_ {
        "compassCenter" => rect(args, 0).and_then(|r| val(compass_center(&r))),
        "compassTiles" => (|| val(compass_tiles(&rect(args, 0)?, tile(1)?, gap(2)?)))(),
        "tileAt" => (|| val(tile_at(&rect(args, 0)?, f(args, 1)?, f(args, 2)?, tile(3)?, gap(4)?)))(),
        "compassZoneAt" => (|| val(compass_zone_at(&rect(args, 0)?, f(args, 1)?, f(args, 2)?, tile(3)?, gap(4)?)))(),
        "dropFit" => (|| {
            let min = opt_arg::<f64>(args, 2)?.unwrap_or_else(core_vm::workspace::drop_compass::drop_min);
            val(drop_fit(arg::<DropSize>(args, 0)?, arg::<CompassZone>(args, 1)?, min, opt_arg::<f64>(args, 3)?.unwrap_or(DROP_GAP)))
        })(),
        "zoneRect" => (|| val(zone_rect(arg::<Box4>(args, 0)?, arg::<CompassZone>(args, 1)?)))(),
        "clampExplorerWidth" => (|| Ok(json!(clamp_explorer_width(f(args, 0)?, opt_arg::<f64>(args, 1)?))))(),
        "parseExplorerWidth" => opt_arg::<String>(args, 0).map(|r| json!(parse_explorer_width(r.as_deref()))),
        "pinnedRoom" => f(args, 0).map(|v| json!(pinned_room(v))),
        "dragWidth" => (|| Ok(json!(drag_width(f(args, 0)?, f(args, 1)?, f(args, 2)?, opt_arg::<f64>(args, 3)?))))(),
        "fitPinnedWidth" => (|| val(fit_pinned_width(f(args, 0)?, f(args, 1)?)))(),
        "fitsPush" => (|| Ok(json!(fits_push(f(args, 0)?, f(args, 1)?))))(),
        _ => return None,
    })
}

fn launch(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "cleanTemplate" => val(clean_template(first(args))),
        "cleanTemplates" => val(clean_templates(first(args))),
        "cleanDefaults" => val(clean_defaults(first(args))),
        "isModelId" => Ok(json!(first(args).as_str().is_some_and(is_model_id))),
        "launchOptionsOf" => opt_arg::<LaunchTemplate>(args, 0).and_then(|t| val(launch_options_of(t.as_ref()))),
        "templateArgsPreview" => arg::<LaunchTemplate>(args, 0).map(|t| json!(template_args_preview(&t))),
        "chooseFor" => (|| {
            let dir = opt_arg::<String>(args, 0)?;
            let defaults = arg::<ProjectDefaults>(args, 1)?;
            let templates = arg::<Vec<LaunchTemplate>>(args, 2)?;
            let fallback = arg::<String>(args, 3)?;
            let table = lookup(args.get(4));
            let has_fn = args.get(4).is_some_and(|v| v.get("$fn").is_some());
            let enabled = |p: &str| !has_fn || by_input(&table, &[json!(p)]).as_bool().unwrap_or(false);
            val(choose_for(dir.as_deref(), &defaults, &templates, &fallback, &enabled))
        })(),
        "launchAgents" => Ok(json!(launch_agents(flag(args, 0)))),
        "stepIndex" => (|| Ok(json!(step_index(f(args, 0)? as i64, f(args, 1)? as i64, f(args, 2)? as i64))))(),
        "launchResumables" => (|| {
            let open: Vec<String> = arg(args, 3)?;
            let max = opt_arg::<usize>(args, 4)?.unwrap_or(5);
            val(launch_resumables(&arg::<Vec<LaunchTerm>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref(), &arg::<String>(args, 2)?, &open, max))
        })(),
        "tabMenu" => (|| {
            let ctx = arg::<TabMenuCtx>(args, 0)?;
            let table = lookup(args.get(1));
            let t = |k: &str, p: Option<&Value>| {
                let mut input = vec![json!(k)];
                if let Some(p) = p {
                    input.push(p.clone());
                }
                by_input(&table, &input).as_str().map_or_else(|| k.to_string(), String::from)
            };
            val(tab_menu(&ctx, &t) as Vec<MenuEntry>)
        })(),
        "moveTargetOf" => arg::<String>(args, 0).map(|id| json!(move_target_of(&id))),
        _ => return None,
    })
}

fn files(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    let line = |i| opt_arg::<f64>(args, i);
    let size = |i| opt_arg::<usize>(args, i).map(|v| v.unwrap_or(WINDOW_ROWS));
    Some(match f_ {
        "isSecretPath" => arg::<String>(args, 0).map(|p| json!(is_secret_path(&p))),
        "fileLabel" => arg::<String>(args, 0).map(|p| json!(file_label(&p))),
        "windowStart" => (|| Ok(json!(window_start(f(args, 0)? as usize, line(1)?, size(2)?))))(),
        "lineWindow" => (|| val(line_window(&arg::<String>(args, 0)?, line(1)?, size(2)?)))(),
        "gitPill" => val(git_pill(first(args))),
        "unavailableOf" => val(unavailable_of(args.first())),
        "placePopover" => (|| val(place_popover(f(args, 0)?, f(args, 1)?, f(args, 2)?, f(args, 3)?, opt_arg::<f64>(args, 4)?.unwrap_or(420.0))))(),
        "checkOptions" => (|| val(check_options(opt_arg::<ScriptsResult>(args, 0)?.as_ref(), flag(args, 1))))(),
        "groupErrors" => arg::<Vec<Value>>(args, 0).and_then(|e| val(group_errors(&e))),
        _ => return None,
    })
}

fn event(args: &[Value]) -> Result<KeyEvent, String> {
    let mut e = arg::<KeyEvent>(args, 0)?;
    let table = lookup(args.first().and_then(|v| v.get("getModifierState")));
    e.alt_graph = by_input(&table, &[json!("AltGraph")]).as_bool().unwrap_or(false);
    Ok(e)
}

fn keys(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "workspaceAction" => (|| {
            let e = event(args)?;
            let bindings = Bindings::default();
            let env = KeyEnv { mac: flag(args, 1), multi_pane: flag(args, 2), groups: flag(args, 3), next: flag(args, 4), recording: false, bindings: &bindings };
            val(workspace_action(&e, &env))
        })(),
        "markKeyAction" => event(args).and_then(|e| val(mark_key_action(&e, flag(args, 1)))),
        "historyKey" => event(args).map(|e| json!(history_key(&e, flag(args, 1)))),
        "pickElementKey" => event(args).map(|e| json!(pick_element_key(&e, flag(args, 1), false))),
        _ => return None,
    })
}

pub fn call(module: &str, f_: &str, args: &[Value]) -> Outcome {
    match module {
        "stage_list" | "focus_mode" => stage(f_, args),
        "pane_overview" | "head_actions" | "pane_boot" => overview(f_, args),
        "drop_compass" | "explorer_pin" => geometry(f_, args),
        "launch_templates" | "launcher" | "tab_menu" => launch(f_, args),
        "workspace_keys" => keys(f_, args),
        "file_hover" | "checks" => files(f_, args),
        _ => None,
    }
}
