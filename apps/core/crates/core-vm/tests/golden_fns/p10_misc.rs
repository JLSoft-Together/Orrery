use core_vm::extensions::catalog::{CLAIMED_PLUGINS, CLAIMED_SERVERS};
use core_vm::extensions::{default_scope, entry_state, filter_rows, group_by_event, others, remove_scope, CatalogEntry, ExtStatus, HookRow, McpServerRow};
use core_vm::telegram::{add_topic, countdown, group_link, pair_link, pick_chat, project_choices, project_label, suggest_topic, suggest_topics, topic_text, topic_url, Chat, Topic};
use core_vm::update::{compare_semver, is_fresh_install, megabytes, parse_tip_state, progress_percent, should_show_whats_new, should_tip, tip_keys, update_available, TipAction, TipState, TipsStore, UpdateState};
use serde_json::{json, Value};

use super::support::{arg, num, opt_arg, val, Env, FnTable, Outcome};

type R = Result<Value, String>;

fn s(args: &[Value], i: usize) -> Result<String, String> {
    arg::<String>(args, i)
}

fn os(args: &[Value], i: usize) -> Result<Option<String>, String> {
    opt_arg::<String>(args, i)
}

fn f(args: &[Value], i: usize) -> f64 {
    match args.get(i) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::Object(o)) => match o.get("$num").and_then(Value::as_str) {
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        _ => 0.0,
    }
}

fn tg_lib(func: &str, args: &[Value]) -> Option<R> {
    let a0 = args.first().cloned().unwrap_or(Value::Null);
    let r = match func {
        "projectLabel" => s(args, 0).map(|d| json!(project_label(&d))),
        "pairLink" => (|| Ok(json!(pair_link(os(args, 0)?.as_deref(), os(args, 1)?.as_deref()))))(),
        "groupLink" => os(args, 0).map(|b| json!(group_link(b.as_deref()))),
        "topicText" => (|| {
            let chat = a0.get("chatId").and_then(Value::as_str).unwrap_or("");
            let thread = a0.get("threadId").and_then(Value::as_i64);
            Ok(json!(topic_text(chat, thread, a0.get("where").and_then(Value::as_str), &s(args, 1)?)))
        })(),
        "countdown" => Ok(json!(countdown(args.first().and_then(Value::as_f64), f(args, 1)))),
        "projectChoices" => (|| {
            let dirs: Vec<Option<String>> = arg(args, 0)?;
            let taken: Vec<String> = arg(args, 1)?;
            val(project_choices(&dirs, &taken))
        })(),
        "suggestTopic" => (|| {
            let topics: Vec<Topic> = arg(args, 0)?;
            val(suggest_topic(&topics, &s(args, 1)?))
        })(),
        "topicUrl" => s(args, 0).map(|c| json!(topic_url(&c, args.get(1).and_then(Value::as_i64)))),
        "suggestTopics" => (|| {
            let projects: Vec<Value> = arg(args, 0)?;
            let topics: Vec<Topic> = arg(args, 1)?;
            let table = FnTable::read(args.get(2)).ok_or("name fn")?;
            let found = suggest_topics(&projects, &topics, |p| table.get(std::slice::from_ref(p)).as_str().unwrap_or("").to_string());
            val(found.into_iter().map(|(i, t)| json!({ "project": projects[i], "topic": t })).collect::<Vec<_>>())
        })(),
        _ => return None,
    };
    Some(r)
}

fn tg_store(func: &str, args: &[Value]) -> Option<R> {
    let r = match func {
        "pickChatAfterDiscover" => (|| {
            let chats: Vec<Chat> = arg(args, 0)?;
            let routes: Vec<Value> = arg(args, 1)?;
            let ids: Vec<String> = routes.iter().filter_map(|r| r.get("chatId").and_then(Value::as_str).map(String::from)).collect();
            let current = os(args, 2)?;
            Ok(json!(pick_chat(&chats, current.as_deref(), &ids)))
        })(),
        "createTopicMerge" => (|| {
            let chats: Vec<Chat> = arg(args, 0)?;
            val(add_topic(&chats, &s(args, 1)?, &arg::<Topic>(args, 2)?))
        })(),
        _ => return None,
    };
    Some(r)
}

fn upd_update(func: &str, args: &[Value]) -> Option<R> {
    let st = || opt_arg::<UpdateState>(args, 0);
    let r = match func {
        "updateAvailable" => st().map(|x| json!(update_available(x.as_ref()))),
        "progressPercent" => st().map(|x| num(progress_percent(x.as_ref()))),
        "megabytes" => Ok(json!(megabytes(f(args, 0)))),
        _ => return None,
    };
    Some(r)
}

fn upd_changelog(func: &str, args: &[Value]) -> Option<R> {
    let r = match func {
        "compareSemver" => (|| Ok(num(compare_semver(&s(args, 0)?, &s(args, 1)?))))(),
        "shouldShowWhatsNew" => (|| Ok(json!(should_show_whats_new(os(args, 0)?.as_deref(), &s(args, 1)?))))(),
        _ => return None,
    };
    Some(r)
}

fn upd_fresh(func: &str, args: &[Value]) -> Option<R> {
    match func {
        "isFreshInstallWith" => Some(arg::<Vec<String>>(args, 0).map(|keys| json!(is_fresh_install(|k| keys.iter().any(|x| x == k))))),
        _ => None,
    }
}

fn tips_snapshot(store: &TipsStore) -> Value {
    json!({ "state": store.state, "current": store.current })
}

fn tips_scenario(args: &[Value]) -> R {
    let input = args.first().cloned().unwrap_or(Value::Null);
    let raw = input.get("raw").and_then(Value::as_str);
    let mut store = TipsStore::new(parse_tip_state(raw));
    let steps = input.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut out = Vec::new();
    for step in &steps {
        let action = step.get("action").cloned().map(serde_json::from_value::<TipAction>).transpose().map_err(|e| e.to_string())?;
        match (step.get("op").and_then(Value::as_str), action) {
            (Some("mouse"), Some(a)) => store.mouse(a, step.get("at").and_then(Value::as_f64).unwrap_or(0.0)),
            (Some("key"), Some(a)) => store.key(a),
            (Some("dismiss"), _) => store.dismiss(),
            (Some("setOff"), _) => store.set_off(step.get("off").and_then(Value::as_bool).unwrap_or(false)),
            _ => return Err("bad step".into()),
        }
        out.push(tips_snapshot(&store));
    }
    Ok(Value::Array(out))
}

fn upd_tips(func: &str, args: &[Value]) -> Option<R> {
    let r = match func {
        "shouldTip" => (|| {
            let state: TipState = arg(args, 0)?;
            let action: TipAction = arg(args, 1)?;
            let uses: Vec<f64> = arg(args, 2)?;
            Ok(json!(should_tip(&state, action, &uses, f(args, 3), f(args, 4))))
        })(),
        "parseTipState" => os(args, 0).and_then(|raw| val(parse_tip_state(raw.as_deref()))),
        "tipKeys" => (|| {
            let action: TipAction = arg(args, 0)?;
            val(tip_keys(action, args.get(1).and_then(Value::as_bool).unwrap_or(false), &core_vm::shortcuts::Bindings::default()))
        })(),
        "tipsScenario" => tips_scenario(args),
        _ => return None,
    };
    Some(r)
}

fn ext_extensions(func: &str, args: &[Value]) -> Option<R> {
    let r = match func {
        "entryState" => (|| {
            let entry: CatalogEntry = arg(args, 0)?;
            let status = opt_arg::<ExtStatus>(args, 1)?;
            let mcp = opt_arg::<Vec<McpServerRow>>(args, 2)?;
            val(entry_state(&entry, status.as_ref(), mcp.as_deref()))
        })(),
        "others" => (|| {
            let status = opt_arg::<ExtStatus>(args, 0)?;
            let mcp = opt_arg::<Vec<McpServerRow>>(args, 1)?;
            val(others(status.as_ref(), mcp.as_deref()))
        })(),
        "defaultScope" => (|| {
            let entry: CatalogEntry = arg(args, 0)?;
            Ok(json!(default_scope(&entry, args.get(1).and_then(Value::as_bool).unwrap_or(false))))
        })(),
        "removeScope" => (|| {
            let scopes: Vec<String> = arg(args, 0)?;
            Ok(json!(remove_scope(&scopes, args.get(1).and_then(Value::as_bool).unwrap_or(false))))
        })(),
        _ => return None,
    };
    Some(r)
}

fn ext_claims(func: &str) -> Option<R> {
    match func {
        "catalogClaims" => Some(Ok(json!({ "servers": CLAIMED_SERVERS, "plugins": CLAIMED_PLUGINS }))),
        _ => None,
    }
}

fn ext_hooks(func: &str, args: &[Value]) -> Option<R> {
    let r = match func {
        "groupByEvent" => arg::<Vec<HookRow>>(args, 0).and_then(|rows| val(group_by_event(&rows))),
        "filterRows" => (|| {
            let rows: Vec<HookRow> = arg(args, 0)?;
            val(filter_rows(&rows, &s(args, 1)?))
        })(),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, func: &str, args: &[Value], _env: &Env) -> Outcome {
    match module {
        "tg_lib" => tg_lib(func, args),
        "tg_store" => tg_store(func, args),
        "upd_update" => upd_update(func, args),
        "upd_changelog" => upd_changelog(func, args),
        "upd_fresh" => upd_fresh(func, args),
        "upd_tips" | "upd_tips_store" => upd_tips(func, args),
        "ext_extensions" => ext_extensions(func, args),
        "ext_claims" => ext_claims(func),
        "ext_hooks" => ext_hooks(func, args),
        _ => None,
    }
}
