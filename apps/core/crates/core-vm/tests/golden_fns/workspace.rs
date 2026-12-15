use std::collections::BTreeMap;

use core_vm::collate::DEFAULT;
use core_vm::workspace::layout::{
    GroupMetaPatch,
    boxes, clean_groups, dividers, dock_group, dock_spot, dock_tree, drop_target_at, edge_at, fold_layout, folded_keys, group_boxes, group_of, groups_of, has_groups,
    is_layout, leaves, meta_of, move_group, move_pane, neighbor, neighbor_group, remove_leaf, set_group_meta, set_ratio, settle_groups, split_leaf, swap_panes,
    take_group, ungrouped, viewport_fits, GroupMeta, LBox, LayoutNode, Rect, Size, MIN_PANE,
};
use core_vm::workspace::presets::{chunk, even_layout, layout_fits, line_of, preset_allowed, preset_layout, same_layout};
use core_vm::workspace::snap::{add_skipped, is_cramped, parse_skipped, ratio_label, snap_ratio, snapped_stop, split_suggestion, HintOpts, PaneSize};
use core_vm::workspace::stage::{follow_active, open_beside, parse_count, parse_mode, parse_pair, seg_of, side_pick, stage_boxes, stage_keys, StageInput, StagePair};
use core_vm::workspace::undo::{clone_tabs, layout_signature, same_pane_set, snapshot_layout};
use core_vm::workspace::Tab;
use serde_json::{json, Map, Value};

use super::rail::{arg_num, num, truthy};
use super::support::{arg, opt_arg, val, Env, FnTable, Outcome};

fn node(args: &[Value], i: usize) -> Result<LayoutNode, String> {
    arg(args, i)
}

fn s(args: &[Value], i: usize) -> Option<String> {
    args.get(i).and_then(Value::as_str).map(str::to_string)
}

fn boxes_json(list: Vec<(String, LBox)>) -> Result<Value, String> {
    let m: BTreeMap<String, LBox> = list.into_iter().collect();
    val(m)
}

fn eq_of(args: &[Value], i: usize) -> impl Fn(&str, &str) -> bool {
    let t = FnTable::read(args.get(i));
    move |a: &str, b: &str| match &t {
        Some(t) => truthy(&t.get(&[json!(a), json!(b)])),
        None => a == b,
    }
}

fn meta_from(v: &Value) -> GroupMeta {
    GroupMeta {
        name: v.get("name").and_then(Value::as_str).map(str::to_string),
        tone: v.get("tone").filter(|t| t.is_number()).map(num),
        folded: v.get("folded").and_then(Value::as_bool),
    }
}

fn size(v: Option<&Value>) -> Option<Size> {
    let v = v?;
    Some(Size { w: v.get("w").map_or(f64::NAN, num), h: v.get("h").map_or(f64::NAN, num) })
}

fn set_json(mut keys: Vec<String>) -> Value {
    keys.sort_by(|a, b| DEFAULT.compare(&json!(a).to_string(), &json!(b).to_string()));
    json!(keys)
}

pub fn layout(f: &str, raw: &[Value], _env: &Env) -> Outcome {
    let patch = raw.get(2).map(patch_from).unwrap_or_default();
    let stripped: Vec<Value> = raw.iter().map(strip_undef).collect();
    let args = stripped.as_slice();
    let run = || -> Result<Value, String> {
        match f {
            "leaves" => val(leaves(&node(args, 0)?)),
            "splitLeaf" => val(split_leaf(&node(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, arg(args, 3)?)),
            "removeLeaf" => val(remove_leaf(&node(args, 0)?, &arg::<String>(args, 1)?)),
            "dockSpot" => val(dock_spot(&node(args, 0)?, s(args, 1).as_deref(), size(args.get(2)).unwrap_or(Size { w: 0.0, h: 0.0 }), size(args.get(3)).unwrap_or(MIN_PANE))),
            "dockTree" => val(dock_tree(&node(args, 0)?, &arg::<String>(args, 1)?, &node(args, 2)?, arg(args, 3)?)),
            "movePane" => val(move_pane(&node(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, arg(args, 3)?)),
            "swapPanes" => val(swap_panes(&node(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?)),
            "edgeAt" => val(edge_at(&arg::<Rect>(args, 0)?, arg_num(args, 1), arg_num(args, 2))),
            "dropTargetAt" => {
                let rects: BTreeMap<String, Rect> = arg(args, 0)?;
                let list: Vec<(String, Rect)> = rects.into_iter().collect();
                val(drop_target_at(&list, arg_num(args, 1), arg_num(args, 2), s(args, 3).as_deref()))
            }
            "setRatio" => val(set_ratio(&node(args, 0)?, &arg::<String>(args, 1)?, arg_num(args, 2))),
            "boxes" => boxes_json(boxes(&node(args, 0)?)),
            "dividers" => val(dividers(&node(args, 0)?)),
            "neighbor" => val(neighbor(&node(args, 0)?, &arg::<String>(args, 1)?, arg(args, 2)?)),
            "isLayout" => val(is_layout(args.first().unwrap_or(&Value::Null))),
            "hasGroups" => val(has_groups(&node(args, 0)?)),
            "groupsOf" => val(groups_of(&node(args, 0)?)),
            "groupOf" => val(group_of(&node(args, 0)?, &arg::<String>(args, 1)?)),
            "groupBoxes" => boxes_json(group_boxes(&node(args, 0)?)),
            "ungrouped" => val(ungrouped(&node(args, 0)?)),
            "settleGroups" => {
                let t = FnTable::read(args.get(1));
                let project_of = |k: &str| t.as_ref().and_then(|t| t.get(&[json!(k)]).as_str().map(str::to_string)).unwrap_or_default();
                val(settle_groups(&node(args, 0)?, &project_of, &eq_of(args, 2)))
            }
            "dockGroup" => {
                let (home, near, project) = (arg::<String>(args, 1)?, arg::<String>(args, 2)?, arg::<String>(args, 3)?);
                val(dock_group(&node(args, 0)?, &home, &near, &project, &node(args, 4)?, arg(args, 5)?, &eq_of(args, 6)))
            }
            "takeGroup" => val(take_group(&node(args, 0)?, &arg::<String>(args, 1)?, &eq_of(args, 2))),
            "moveGroup" => val(move_group(&node(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?, arg(args, 3)?, &eq_of(args, 4))),
            "metaOf" => val(meta_of(&meta_from(args.first().unwrap_or(&Value::Null)))),
            "cleanGroups" => val(clean_groups(&node(args, 0)?)),
            "setGroupMeta" => val(set_group_meta(&node(args, 0)?, &arg::<String>(args, 1)?, &patch, &eq_of(args, 3))),
            "neighborGroup" => val(neighbor_group(&node(args, 0)?, &arg::<String>(args, 1)?, arg(args, 2)?)),
            "foldLayout" => val(fold_layout(&node(args, 0)?, size(args.get(1)).unwrap_or(Size { w: 0.0, h: 0.0 }), size(args.get(2)).unwrap_or(Size { w: 0.0, h: 0.0 }))),
            "foldedKeys" => Ok(set_json(folded_keys(&node(args, 0)?))),
            "viewportFits" => val(viewport_fits(arg_num(args, 0), arg_num(args, 1))),
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

pub fn presets(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "chunk" => val(chunk(&arg::<Vec<Value>>(args, 0)?, arg_num(args, 1) as usize)),
            "evenLayout" => val(even_layout(&node(args, 0)?)),
            "layoutFits" => {
                let gap = args.get(3).filter(|v| !v.is_null()).map(num);
                val(layout_fits(&node(args, 0)?, size(args.get(1)).unwrap_or(Size { w: 0.0, h: 0.0 }), size(args.get(2)), gap))
            }
            "lineOf" => val(line_of(&arg::<Vec<LayoutNode>>(args, 0)?, arg(args, 1)?)),
            "presetAllowed" => val(preset_allowed(&node(args, 0)?)),
            "presetLayout" => val(preset_layout(arg(args, 0)?, &arg::<Vec<String>>(args, 1)?, s(args, 2).as_deref())),
            "sameLayout" => val(same_layout(&node(args, 0)?, &node(args, 1)?)),
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

fn opt_num(args: &[Value], i: usize) -> Option<f64> {
    args.get(i).filter(|v| !v.is_null()).map(num)
}

pub fn snap(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "snapRatio" => {
                let stops: Option<Vec<f64>> = args.get(3).and_then(Value::as_array).map(|a| a.iter().map(num).collect());
                val(snap_ratio(arg_num(args, 0), arg_num(args, 1), opt_num(args, 2), stops.as_deref()))
            }
            "snappedStop" => {
                let stops: Option<Vec<f64>> = args.get(1).and_then(Value::as_array).map(|a| a.iter().map(num).collect());
                val(snapped_stop(arg_num(args, 0), stops.as_deref()))
            }
            "ratioLabel" => val(ratio_label(arg_num(args, 0))),
            "addSkipped" => val(add_skipped(&arg::<Vec<String>>(args, 0)?, &arg::<String>(args, 1)?)),
            "isCramped" => {
                let p = args.first().cloned().unwrap_or(Value::Null);
                val(is_cramped(p.get("w").map_or(f64::NAN, num), p.get("h").map_or(f64::NAN, num), opt_num(args, 1), opt_num(args, 2)))
            }
            "parseSkipped" => val(parse_skipped(s(args, 0).as_deref())),
            "splitSuggestion" => {
                let opts: HintOpts = opt_arg(args, 1)?.unwrap_or_default();
                val(split_suggestion(&arg::<Vec<PaneSize>>(args, 0)?, opts))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

pub fn undo(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        let tabs_of = |v: &Value| -> Result<Vec<Tab>, String> { serde_json::from_value(v.get("tabs").cloned().unwrap_or(Value::Null)).map_err(|e| e.to_string()) };
        match f {
            "cloneTabs" => val(clone_tabs(&tabs_of(&args[0])?)),
            "layoutSignature" => val(layout_signature(&arg::<Vec<Tab>>(args, 0)?)),
            "samePaneSet" => val(same_pane_set(&tabs_of(&args[0])?, &arg::<Vec<String>>(args, 1)?)),
            "snapshotLayout" => {
                let panes: Vec<Map<String, Value>> = arg(args, 1)?;
                let pairs: Vec<(&str, Option<&str>)> = panes.iter().map(|p| (p.get("key").and_then(Value::as_str).unwrap_or(""), p.get("project").and_then(Value::as_str))).collect();
                val(snapshot_layout(&arg::<Vec<Tab>>(args, 0)?, pairs, s(args, 2).as_deref()))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

pub fn stage(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "followActive" => val(follow_active(&arg::<StagePair>(args, 0)?, s(args, 1).as_deref())),
            "openBeside" => val(open_beside(&arg::<StagePair>(args, 0)?, &arg::<String>(args, 1)?, s(args, 2).as_deref())),
            "parseCount" => val(parse_count(s(args, 0).as_deref())),
            "parseMode" => val(parse_mode(s(args, 0).as_deref())),
            "parsePair" => val(parse_pair(s(args, 0).as_deref())),
            "segOf" => val(seg_of(arg(args, 0)?, arg_num(args, 1) as usize)),
            "sidePick" => {
                let t = FnTable::read(args.get(2));
                let recent = |k: &str| t.as_ref().map_or(f64::NAN, |t| num(&t.get(&[json!(k)])));
                val(side_pick(&arg::<Vec<String>>(args, 0)?, s(args, 1).as_deref(), &recent))
            }
            "stageBoxes" => boxes_json(stage_boxes(&arg::<Vec<String>>(args, 0)?)),
            "stageKeys" => {
                let o = args.first().cloned().unwrap_or(Value::Null);
                let pair: StagePair = serde_json::from_value(o["pair"].clone()).map_err(|e| e.to_string())?;
                let keys: Vec<String> = serde_json::from_value(o["keys"].clone()).map_err(|e| e.to_string())?;
                let t = FnTable::read(o.get("recent"));
                let recent = |k: &str| t.as_ref().map_or(f64::NAN, |t| num(&t.get(&[json!(k)])));
                let active = o.get("active").and_then(Value::as_str);
                let input = StageInput {
                    pair: &pair,
                    count: o.get("count").map_or(1.0, num) as u8,
                    active,
                    keys: &keys,
                    single: o.get("single").is_some_and(truthy),
                    recent: t.is_some().then_some(&recent as &dyn Fn(&str) -> f64),
                };
                val(stage_keys(&input))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

fn strip_undef(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.iter().filter(|(_, x)| x.get("$undef").is_none()).map(|(k, x)| (k.clone(), strip_undef(x))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(strip_undef).collect()),
        _ => v.clone(),
    }
}

fn patch_from(v: &Value) -> GroupMetaPatch {
    let field = |k: &str| v.get(k).map(|x| if x.get("$undef").is_some() { Value::Null } else { x.clone() });
    GroupMetaPatch {
        name: field("name").map(|x| x.as_str().map(str::to_string)),
        tone: field("tone").map(|x| x.is_number().then(|| num(&x))),
        folded: field("folded").map(|x| x.as_bool()),
    }
}
