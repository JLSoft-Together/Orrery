use std::collections::BTreeMap;

use core_vm::workspace::closed::{agent_now, reopen_as, session_link_patch};
use core_vm::workspace::layout::leaves;
use core_vm::workspace::model::pane_project_of;
use core_vm::workspace::{primary_pane_key, tab_project, Pane, Tab};
use serde_json::{json, Value};

use super::support::{arg, val, Env, FnTable, Outcome};

fn panes_of(table: Option<FnTable>, keys: &[String]) -> BTreeMap<String, Pane> {
    let Some(t) = table else { return BTreeMap::new() };
    keys.iter().filter_map(|k| serde_json::from_value::<Pane>(t.get(&[json!(k)])).ok().filter(|p| !p.key.is_empty()).map(|p| (k.clone(), p))).collect()
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "presetOf" => {
                let p: Pane = arg(args, 0)?;
                Ok(json!(p.preset_now()))
            }
            "workCwd" => {
                let p: Pane = arg(args, 0)?;
                Ok(json!(p.work_cwd()))
            }
            "reopenAs" => val(reopen_as(&arg::<Pane>(args, 0)?)),
            "agentNow" => {
                let p: Pane = arg(args, 0)?;
                let term = args.get(1).filter(|t| t.is_object());
                let status = term.and_then(|t| t.get("status")).and_then(Value::as_str);
                let provider = term.and_then(|t| t.get("provider")).and_then(Value::as_str);
                Ok(json!(agent_now(&p.preset, p.agent.as_deref(), p.terminal_id.as_deref(), status.map(|s| (s, provider)))))
            }
            "sessionLinkPatch" => {
                let p: Pane = arg(args, 0)?;
                let id: String = arg(args, 1)?;
                let turned: bool = arg(args, 2)?;
                val(session_link_patch(&p, &id, turned))
            }
            "primaryPaneKey" => {
                let root = arg(args, 0)?;
                let panes = panes_of(FnTable::read(args.get(1)), &leaves(&root));
                Ok(json!(primary_pane_key(&root, &|k| panes.get(k))))
            }
            "tabProject" => {
                let tab: Tab = arg(args, 0)?;
                let panes = panes_of(FnTable::read(args.get(1)), &leaves(&tab.root));
                Ok(json!(tab_project(&tab, &|k| panes.get(k))))
            }
            "paneProjectOf" => {
                let tab: Option<Tab> = arg(args, 0)?;
                let pane: Pane = arg(args, 1)?;
                let keys = tab.as_ref().map(|t| leaves(&t.root)).unwrap_or_default();
                let panes = panes_of(FnTable::read(args.get(2)), &keys);
                Ok(json!(pane_project_of(tab.as_ref(), &pane, &|k| panes.get(k))))
            }
            _ => Err(format!("ws_store: {f}")),
        }
    };
    Some(run())
}
