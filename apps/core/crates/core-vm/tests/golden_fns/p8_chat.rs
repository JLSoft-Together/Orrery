use core_vm::chat::commit::{chip_percent, chip_target, parse_commit_sessions, CommitChip};
use core_vm::chat::inline::{parse_inline, safe_href};
use core_vm::chat::markdown::parse_markdown;
use core_vm::chat::model::{apply_items, apply_page, chat_view, parse_chat_item, parse_chat_items, parse_chat_page, parse_chat_poll, tool_cat, ChatFile, ChatItem, ChatLog, ChatPageData};
use core_vm::chat::target::{pane_chat_target, pick_turn, PaneChatSource, TermChatSource};
use core_vm::chat::view::{anchor_top, file_totals, join_root, near_bottom, split_path, tool_parts, top_action, window_of};
use serde_json::{json, Value};
use std::collections::BTreeMap;

use super::support::{arg, opt_arg, val, Outcome};

fn first(args: &[Value]) -> &Value {
    args.first().unwrap_or(&Value::Null)
}

fn f64_at(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn flag(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

fn model(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "parseChatItem" => val(parse_chat_item(first(args))),
        "parseChatItems" => val(parse_chat_items(first(args))),
        "parseChatPage" => val(parse_chat_page(first(args))),
        "parseChatPoll" => val(parse_chat_poll(first(args))),
        "applyPage" => (|| val(apply_page(&arg::<ChatLog>(args, 0)?, &arg::<ChatPageData>(args, 1)?, flag(args, 2))))(),
        "applyItems" => (|| val(apply_items(&arg::<ChatLog>(args, 0)?, &arg::<String>(args, 1)?, &arg::<Vec<ChatItem>>(args, 2)?)))(),
        "chatView" => arg::<ChatLog>(args, 0).and_then(|l| val(chat_view(&l))),
        "toolCat" => Ok(json!(tool_cat(Some(first(args))))),
        "toolParts" => arg::<BTreeMap<String, u64>>(args, 0).and_then(|s| val(tool_parts(&s))),
        "fileTotals" => arg::<Vec<ChatFile>>(args, 0).and_then(|s| val(file_totals(&s))),
        "splitPath" => arg::<String>(args, 0).and_then(|s| val(split_path(&s))),
        "joinRoot" => (|| Ok(json!(join_root(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "windowOf" => (|| val(window_of(&arg::<Vec<Value>>(args, 0)?, f64_at(args, 1)? as i64)))(),
        "topAction" => (|| val(top_action(f64_at(args, 0)? as usize, f64_at(args, 1)? as usize, opt_arg::<u64>(args, 2)?, flag(args, 3))))(),
        "anchorTop" => (|| Ok(json!(anchor_top(f64_at(args, 0)?, f64_at(args, 1)?, f64_at(args, 2)?))))(),
        "nearBottom" => (|| Ok(json!(near_bottom(f64_at(args, 0)?, f64_at(args, 1)?, f64_at(args, 2)?))))(),
        _ => return None,
    })
}

fn markdown(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "parseMarkdown" => arg::<String>(args, 0).and_then(|s| val(parse_markdown(&s))),
        "parseInline" => arg::<String>(args, 0).and_then(|s| val(parse_inline(&s))),
        "safeHref" => arg::<String>(args, 0).and_then(|s| val(safe_href(&s))),
        _ => return None,
    })
}

fn misc(module: &str, f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match (module, f) {
        ("chat_turn_at", "pickTurn") => (|| val(pick_turn(&arg::<Vec<ChatItem>>(args, 0)?, f64_at(args, 1)?)))(),
        ("chat_export", "paneChatTarget") => (|| {
            let pane = opt_arg::<PaneChatSource>(args, 0)?;
            let term = opt_arg::<TermChatSource>(args, 1)?;
            val(pane_chat_target(pane.as_ref(), term.as_ref()))
        })(),
        ("commit_sessions", "parseCommitSessions") => val(parse_commit_sessions(first(args))),
        ("commit_sessions", "chipTarget") => arg::<CommitChip>(args, 0).and_then(|c| val(chip_target(&c))),
        ("commit_sessions", "chipPercent") => arg::<CommitChip>(args, 0).map(|c| json!(chip_percent(&c))),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "chat_model" => model(f, args),
        "chat_markdown" => markdown(f, args),
        "chat_turn_at" | "chat_export" | "commit_sessions" => misc(module, f, args),
        _ => None,
    }
}
