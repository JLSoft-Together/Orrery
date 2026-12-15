use std::collections::BTreeMap;

use core_vm::workspace::layouts::{capture_layout, layout_counts, CaptureOptions};
use core_vm::workspace::model::{Pane, Tab};
use core_vm::workspace::store::LayoutPane;
use serde_json::Value;

use super::agent_tools::calls_of;
use super::support::{arg, val, Outcome};

fn captured(args: &[Value]) -> Result<Value, String> {
    let tabs: Vec<Tab> = arg(args, 0)?;
    let panes: Vec<Pane> = arg(args, 1)?;
    let table = args.get(2).filter(|v| v.get("$fn").is_some()).map(calls_of).unwrap_or_default();
    let opts = args.get(3).cloned().unwrap_or(Value::Null);
    let text = |k: &str| opts.get(k).and_then(Value::as_str).map(str::to_string);
    let flag = |k: &str| opts.get(k).and_then(Value::as_bool).unwrap_or(false);
    let options = CaptureOptions { project: text("project").unwrap_or_default(), name: text("name").unwrap_or_default(), resume: flag("resume"), id: text("id"), open_on_start: flag("openOnStart") };
    let inside = |p: &Pane| {
        table
            .iter()
            .find(|(i, _)| i.first().and_then(|x| x.get("cwd")).and_then(Value::as_str) == p.cwd.as_deref())
            .and_then(|(_, o)| o.as_bool())
            .unwrap_or(false)
    };
    val(capture_layout(&tabs, &panes, &inside, &options))
}

fn counts(args: &[Value]) -> Result<Value, String> {
    let input = args.first().cloned().unwrap_or(Value::Null);
    let panes: BTreeMap<String, LayoutPane> = serde_json::from_value(input.get("panes").cloned().unwrap_or(Value::Null)).map_err(|e| e.to_string())?;
    let tabs = input.get("tabs").and_then(Value::as_array).map_or(0, Vec::len);
    val(layout_counts(&panes, tabs))
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    if module != "layouts" {
        return None;
    }
    Some(match f {
        "captureLayout" => captured(args),
        "layoutCounts" => counts(args),
        _ => return None,
    })
}
