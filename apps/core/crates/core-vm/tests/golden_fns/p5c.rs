use core_vm::derive::menus::MenuEntry;
use core_vm::workspace::compact::{compact_state, compact_tick, handoff_file, CompactFlow, LocalStamp};
use serde_json::{json, Value};

use super::agent_tools::calls_of;
use super::support::{arg, opt_arg, parse_iso_ms, val, Env, Outcome};

fn flow_arg(args: &[Value], i: usize) -> Result<Option<CompactFlow>, String> {
    opt_arg::<CompactFlow>(args, i)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    if module != "compact_handoff" {
        return None;
    }
    Some(match f {
        "handoffFile" => (|| {
            let at = parse_iso_ms(&arg::<String>(args, 1)?).ok_or("arg 1: date")?;
            Ok(json!(handoff_file(&arg::<String>(args, 0)?, &LocalStamp::from_ms(at, env.offset_min(at)))))
        })(),
        "compactState" => (|| val(compact_state(opt_arg::<String>(args, 0)?.as_deref(), flow_arg(args, 1)?.is_some()).as_str()))(),
        "compactTick" => (|| {
            let flow = flow_arg(args, 0)?.ok_or("arg 0: flow")?;
            let now = args.get(1).cloned().unwrap_or(Value::Null);
            let status = now.get("status").and_then(Value::as_str);
            let compactions = now.get("compactions").and_then(Value::as_f64).unwrap_or(0.0);
            let (next, action) = compact_tick(&flow, status, compactions);
            Ok(json!({ "flow": val(next)?, "action": action }))
        })(),
        "compactEntry" => (|| {
            let table = args.get(1).filter(|v| v.get("$fn").is_some()).map(calls_of).unwrap_or_default();
            let t = |k: &str, p: Option<&Value>| {
                let mut input = vec![json!(k)];
                if let Some(p) = p {
                    input.push(p.clone());
                }
                table.iter().find(|(i, _)| *i == input).and_then(|(_, o)| o.as_str().map(String::from)).unwrap_or_else(|| k.to_string())
            };
            val(core_vm::derive::rail_menu::compact_entry(opt_arg::<String>(args, 0)?.as_deref(), &t) as Vec<MenuEntry>)
        })(),
        _ => return None,
    })
}
