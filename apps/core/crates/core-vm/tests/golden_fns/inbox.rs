use std::collections::{HashMap, HashSet};

use core_vm::derive::inbox::{
    inbox_groups, inbox_items, inbox_tone, next_inbox_item, prune_dismissed, InboxClash, InboxInput, InboxItem, InboxMenu, InboxNote, InboxPane,
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::rows::{rows, Row};
use super::support::{arg, opt_arg, val, Env, FnTable, Outcome};

#[derive(Deserialize)]
struct Since {
    since: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    #[serde(default)]
    loops: HashMap<String, Since>,
    #[serde(default)]
    stuck: HashSet<String>,
    #[serde(default)]
    failed_roots: Vec<String>,
    #[serde(default)]
    done_unseen: HashSet<String>,
    notes: Option<HashMap<String, InboxNote>>,
    #[serde(default)]
    menus: Vec<InboxMenu>,
    #[serde(default)]
    clashes: Vec<InboxClash>,
    #[serde(default)]
    panes: Vec<InboxPane>,
    #[serde(default)]
    dismissed: HashMap<String, String>,
}

fn items(args: &[Value]) -> Result<Value, String> {
    let raw = args.first().cloned().unwrap_or(Value::Null);
    let i: Input = serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
    let terminals: Vec<Row> = rows(&[raw.get("terminals").cloned().unwrap_or(json!([]))], 0)?;
    let loops: HashMap<String, String> = i.loops.into_iter().map(|(k, v)| (k, v.since)).collect();
    let pane_tab = FnTable::read(raw.get("paneOf"));
    let snooze_tab = FnTable::read(raw.get("snoozed"));
    let pane_of = |id: &str| pane_tab.as_ref().and_then(|t| t.get(&[json!(id)]).as_str().map(str::to_string));
    let snoozed = |k: &str| snooze_tab.as_ref().is_some_and(|t| t.get(&[json!(k)]) == Value::Bool(true));
    let input = InboxInput {
        terminals: &terminals,
        loops: &loops,
        stuck: &i.stuck,
        failed_roots: &i.failed_roots,
        done_unseen: &i.done_unseen,
        notes: i.notes.as_ref(),
        menus: &i.menus,
        clashes: &i.clashes,
        panes: &i.panes,
        pane_of: pane_tab.is_some().then_some(&pane_of as &dyn Fn(&str) -> Option<String>),
        snoozed: snooze_tab.is_some().then_some(&snoozed as &dyn Fn(&str) -> bool),
        dismissed: &i.dismissed,
    };
    val(inbox_items(&input))
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "inboxItems" => items(args),
            "inboxGroups" => val(inbox_groups(&arg::<Vec<InboxItem>>(args, 0)?)),
            "nextInboxItem" => {
                let list: Vec<InboxItem> = arg(args, 0)?;
                let current: Option<String> = opt_arg(args, 1)?;
                val(next_inbox_item(&list, current.as_deref()))
            }
            "inboxTone" => val(inbox_tone(&arg::<Vec<InboxItem>>(args, 0)?)),
            "pruneDismissed" => {
                let dismissed: HashMap<String, String> = arg(args, 0)?;
                let live: HashSet<String> = arg(args, 1)?;
                val(prune_dismissed(&dismissed, &live))
            }
            _ => Err(String::new()),
        }
    };
    matches!(f, "inboxItems" | "inboxGroups" | "nextInboxItem" | "inboxTone" | "pruneDismissed").then(run)
}
