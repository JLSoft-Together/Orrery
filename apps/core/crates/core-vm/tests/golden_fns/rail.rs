use std::collections::HashMap;

use core_vm::derive::rail::{
    apply_order, build_rail, is_peer_news, is_solo, latest_peer, main_checkout, pane_state, peer_slot, pin_at, rail_items, repo_facts, row_lines, run_state, shows_checkouts,
    state_word, tab_stop_of, tree_ids, Ordered, RailCheckout, RailCluster, RailInput, RailPeer, RailRow, RailSession, RailState, RepoFacts, RunBadge,
};
use core_vm::workspace::{Pane, Tab};
use serde::Deserialize;
use serde_json::{json, Value};

use super::support::{arg, opt_arg, val, Env, FnTable, Outcome};

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Object(o) => !(o.len() == 1 && o.get("$num").and_then(Value::as_str) == Some("NaN")),
        Value::Array(_) => true,
    }
}

pub fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Object(o) => match o.get("$num").and_then(Value::as_str) {
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        _ => f64::NAN,
    }
}

pub fn arg_num(args: &[Value], i: usize) -> f64 {
    args.get(i).map_or(f64::NAN, num)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw {
    tabs: Vec<Value>,
    panes: Vec<Value>,
    active_key: Option<String>,
    #[serde(default)]
    history: Vec<String>,
    #[serde(default)]
    order: Vec<String>,
}

fn table(input: &Value, k: &str) -> Option<FnTable> {
    input.get(k).filter(|v| v.get("$fn").is_some()).map(|v| FnTable::read(Some(v)).unwrap_or_else(|| FnTable::read(Some(&json!({ "calls": [] }))).unwrap()))
}

fn build(args: &[Value]) -> Result<Value, String> {
    let input = args.first().cloned().unwrap_or(Value::Null);
    let raw: Raw = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    let tabs: Vec<Tab> = raw.tabs.iter().map(|t| serde_json::from_value(t.clone())).collect::<Result<_, _>>().map_err(|e| format!("tab: {e}"))?;
    let panes: Vec<Pane> = raw.panes.iter().map(|p| serde_json::from_value(p.clone())).collect::<Result<_, _>>().map_err(|e| format!("pane: {e}"))?;
    let raw_pane: HashMap<String, Value> = raw.panes.iter().map(|p| (p["key"].as_str().unwrap_or("").to_string(), p.clone())).collect();
    let raw_tab: HashMap<String, Value> = raw.tabs.iter().map(|t| (t["key"].as_str().unwrap_or("").to_string(), t.clone())).collect();
    let pv = |p: &Pane| raw_pane.get(&p.key).cloned().unwrap_or(Value::Null);
    let session_t = table(&input, "sessionOf");
    let facts_t = table(&input, "factsOf");
    let label_t = table(&input, "labelOf");
    let title_t = table(&input, "tabTitleOf");
    let agent_t = table(&input, "agentLabel");
    let run_t = table(&input, "runOf");
    let peer_t = table(&input, "peerOf");
    let get = |t: &Option<FnTable>, a: &[Value]| t.as_ref().map_or(Value::Null, |t| t.get(a));
    let session_of = |p: &Pane| serde_json::from_value::<Option<RailSession>>(get(&session_t, &[pv(p)])).ok().flatten();
    let facts_of = |d: &str, history: bool| {
        let a = if history { vec![json!(d), json!(true)] } else { vec![json!(d)] };
        serde_json::from_value::<Option<RepoFacts>>(get(&facts_t, &a)).ok().flatten()
    };
    let label_of = |p: &Pane| get(&label_t, &[pv(p)]).as_str().unwrap_or("").to_string();
    let title_of = |t: &Tab| get(&title_t, &[raw_tab.get(&t.key).cloned().unwrap_or(Value::Null)]).as_str().unwrap_or("").to_string();
    let agent_label = |p: &str| get(&agent_t, &[json!(p)]).as_str().unwrap_or("").to_string();
    let run_of = |p: &Pane| serde_json::from_value::<Option<RunBadge>>(get(&run_t, &[pv(p)])).ok().flatten();
    let peer_of = |p: &Pane| serde_json::from_value::<Option<RailPeer>>(get(&peer_t, &[pv(p)])).ok().flatten();
    let rail = build_rail(&RailInput {
        tabs: &tabs,
        panes: &panes,
        active_key: raw.active_key.as_deref(),
        session_of: &session_of,
        facts_of: &facts_of,
        label_of: &label_of,
        tab_title_of: title_t.is_some().then_some(&title_of as &dyn Fn(&Tab) -> String),
        agent_label: &agent_label,
        run_of: run_t.is_some().then_some(&run_of as &dyn Fn(&Pane) -> Option<RunBadge>),
        peer_of: peer_t.is_some().then_some(&peer_of as &dyn Fn(&Pane) -> Option<RailPeer>),
        history: &raw.history,
        order: &raw.order,
    });
    val(rail)
}

fn collapsed(args: &[Value], i: usize) -> impl Fn(&str) -> bool {
    let t = FnTable::read(args.get(i));
    move |k: &str| t.as_ref().is_some_and(|t| truthy(&t.get(&[json!(k)])))
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "buildRail" => build(args),
            "paneState" => {
                let pane: Pane = arg(args, 0)?;
                let session: Option<RailSession> = opt_arg(args, 1)?;
                val(pane_state(&pane, session.as_ref()))
            }
            "stateWord" => val(state_word(arg(args, 0)?, arg_num(args, 1))),
            "runState" => val(run_state(opt_arg(args, 0)?)),
            "railItems" => {
                let k: RailCheckout = arg(args, 0)?;
                val(rail_items(&k.rows, &k.groups))
            }
            "rowLines" => {
                let row: RailRow = arg(args, 0)?;
                val(row_lines(&row, &arg::<String>(args, 1)?))
            }
            "showsCheckouts" => val(shows_checkouts(&arg::<RailCluster>(args, 0)?.checkouts)),
            "isSolo" => {
                let c: RailCluster = arg(args, 0)?;
                val(is_solo(c.live, &c.checkouts))
            }
            "treeIds" => val(tree_ids(&arg::<Vec<RailCluster>>(args, 0)?, &collapsed(args, 1))),
            "tabStopOf" => {
                let last: Option<String> = opt_arg(args, 2)?;
                val(tab_stop_of(&arg::<Vec<RailCluster>>(args, 0)?, &collapsed(args, 1), last.as_deref()))
            }
            "latestPeer" => {
                let rows: Vec<Value> = arg(args, 0)?;
                let peers: Vec<Option<RailPeer>> = rows.iter().map(|r| r.get("peer").and_then(|p| serde_json::from_value(p.clone()).ok())).collect();
                let keep_t = FnTable::read(args.get(1));
                let keep = |p: &RailPeer| keep_t.as_ref().is_none_or(|t| truthy(&t.get(&[serde_json::to_value(p).unwrap_or(Value::Null)])));
                val(latest_peer(peers.iter().map(Option::as_ref), &keep))
            }
            "peerSlot" => {
                let state: Option<RailState> = opt_arg(args, 0)?;
                val(peer_slot(state, args.get(1).is_some_and(truthy)))
            }
            "isPeerNews" => {
                let p: Option<RailPeer> = opt_arg(args, 0)?;
                val(is_peer_news(p.as_ref()))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

struct Loose(Value);

impl Ordered for Loose {
    fn order_key(&self) -> &str {
        self.0.get("key").and_then(Value::as_str).unwrap_or("")
    }

    fn order_aliases(&self) -> &[String] {
        &[]
    }
}

struct WithAliases(Loose, Vec<String>);

impl Ordered for WithAliases {
    fn order_key(&self) -> &str {
        self.0.order_key()
    }

    fn order_aliases(&self) -> &[String] {
        &self.1
    }
}

pub fn order(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "applyOrder" => {
                let list: Vec<Value> = arg(args, 0)?;
                let order: Vec<String> = arg(args, 1)?;
                let items: Vec<WithAliases> = list
                    .into_iter()
                    .map(|v| {
                        let aliases = v.get("aliases").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or_default();
                        WithAliases(Loose(v), aliases)
                    })
                    .collect();
                Ok(Value::Array(apply_order(items, &order).into_iter().map(|w| w.0 .0).collect()))
            }
            "pinAt" => {
                let list: Vec<Value> = arg(args, 0)?;
                let keys: Vec<String> = list.iter().map(|v| v.get("key").and_then(Value::as_str).unwrap_or("").to_string()).collect();
                let (from, to) = (arg_num(args, 1), arg_num(args, 2));
                if !(from >= 0.0 && to >= 0.0) {
                    return Ok(Value::Null);
                }
                val(pin_at(&keys, from as usize, to as usize, &arg::<Vec<String>>(args, 3)?))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}

pub fn repo(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "mainCheckout" => val(main_checkout(&arg::<String>(args, 0)?)),
            "repoFacts" => {
                let common: Option<String> = opt_arg(args, 2)?;
                val(repo_facts(&arg::<String>(args, 0)?, args.get(1).is_some_and(truthy), common.as_deref()))
            }
            _ => Err(format!("unknown fn {f}")),
        }
    };
    Some(run())
}
