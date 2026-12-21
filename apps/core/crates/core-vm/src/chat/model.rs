use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::cut_utf16;

pub use super::plan::ChatPlanItem;
use super::plan::parse_plan;

pub const TOOL_CATS: [&str; 7] = ["edit", "run", "read", "search", "web", "agent", "other"];
pub const SYS_KINDS: [&str; 4] = ["stop", "error", "limit", "compact"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatTool {
    pub tool: String,
    pub cat: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub err: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatFile {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub del: Option<u64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub out: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum ChatBody {
    Me {
        text: String,
        #[serde(default, skip_serializing_if = "is_false")]
        cut: bool,
    },
    Ai {
        text: String,
        #[serde(default, skip_serializing_if = "is_false")]
        cut: bool,
    },
    Tools {
        sum: BTreeMap<String, u64>,
        items: Vec<ChatTool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        more: Option<u64>,
    },
    Files {
        root: String,
        files: Vec<ChatFile>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        more: Option<u64>,
    },
    Plan {
        source: String,
        items: Vec<ChatPlanItem>,
        done: u32,
        total: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recap: Option<String>,
        subagents_running: u32,
    },
    Sys {
        kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatItem {
    pub id: String,
    pub seq: u64,
    #[serde(default)]
    pub rev: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
    #[serde(flatten)]
    pub body: ChatBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChatLog {
    pub gen: Option<String>,
    pub agent: Option<String>,
    pub items: BTreeMap<String, ChatItem>,
    pub older: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatPageData {
    pub gen: String,
    pub agent: Option<String>,
    pub items: Vec<ChatItem>,
    pub older: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ChatPoll {
    Reset { reset: bool },
    Items { reset: bool, gen: String, items: Vec<ChatItem> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Applied {
    pub log: ChatLog,
    pub stale: bool,
}

pub(crate) fn text(v: Option<&Value>, max: usize) -> Option<String> {
    v.and_then(Value::as_str).map(|s| cut_utf16(s, max).to_string())
}

pub(crate) fn count(v: Option<&Value>) -> Option<u64> {
    let n = v?.as_f64()?;
    (n.is_finite() && n >= 0.0).then(|| n.floor() as u64)
}

pub fn empty_log() -> ChatLog {
    ChatLog::default()
}

pub fn tool_cat(v: Option<&Value>) -> String {
    match v.and_then(Value::as_str) {
        Some(s) if TOOL_CATS.contains(&s) => s.to_string(),
        _ => "other".to_string(),
    }
}

fn parse_tool(raw: &Value) -> Option<ChatTool> {
    let o = raw.as_object()?;
    let tool = text(o.get("tool"), 40).filter(|t| !t.is_empty())?;
    let target = text(o.get("target"), 120).filter(|t| !t.is_empty());
    Some(ChatTool { tool, cat: tool_cat(o.get("cat")), target, err: o.get("err") == Some(&Value::Bool(true)) })
}

fn parse_file(raw: &Value) -> Option<ChatFile> {
    let o = raw.as_object()?;
    let path = text(o.get("path"), 300).filter(|t| !t.is_empty())?;
    Some(ChatFile { path, add: count(o.get("add")), del: count(o.get("del")), out: o.get("out") == Some(&Value::Bool(true)) })
}

fn parse_sum(raw: Option<&Value>) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    let Some(o) = raw.and_then(Value::as_object) else { return out };
    for (key, value) in o {
        let Some(n) = count(Some(value)).filter(|n| *n > 0) else { continue };
        *out.entry(tool_cat(Some(&Value::String(key.clone())))).or_insert(0) += n;
    }
    out
}

pub fn parse_chat_item(raw: &Value) -> Option<ChatItem> {
    let o = raw.as_object()?;
    let id = text(o.get("id"), 64).filter(|t| !t.is_empty())?;
    let seq = count(o.get("seq"))?;
    let at = count(o.get("at"));
    let rev = count(o.get("rev")).unwrap_or(0);
    let more = count(o.get("more")).filter(|m| *m > 0);
    let body = match o.get("k").and_then(Value::as_str)? {
        k @ ("me" | "ai") => {
            let body = text(o.get("text"), if k == "me" { 4000 } else { 8000 })?;
            let cut = o.get("cut") == Some(&Value::Bool(true));
            if k == "me" { ChatBody::Me { text: body, cut } } else { ChatBody::Ai { text: body, cut } }
        }
        "tools" => {
            let items = o.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(parse_tool).collect()).unwrap_or_default();
            ChatBody::Tools { sum: parse_sum(o.get("sum")), items, more }
        }
        "files" => {
            let files = o.get("files").and_then(Value::as_array).map(|a| a.iter().filter_map(parse_file).collect()).unwrap_or_default();
            ChatBody::Files { root: text(o.get("root"), 1000).unwrap_or_default(), files, more }
        }
        "plan" => parse_plan(o),
        "sys" => {
            let kind = o.get("kind").and_then(Value::as_str).filter(|k| SYS_KINDS.contains(k)).unwrap_or("error").to_string();
            ChatBody::Sys { kind, text: text(o.get("text"), 300).filter(|t| !t.is_empty()) }
        }
        _ => return None,
    };
    Some(ChatItem { id, seq, rev, at, body })
}

pub fn parse_chat_items(raw: &Value) -> Vec<ChatItem> {
    raw.as_array().map(|a| a.iter().filter_map(parse_chat_item).collect()).unwrap_or_default()
}

fn agent_of(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).filter(|a| *a == "claude" || *a == "codex").map(String::from)
}

pub fn parse_chat_page(raw: &Value) -> Option<ChatPageData> {
    let o = raw.as_object()?;
    if o.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let gen = o.get("gen")?.as_str()?.to_string();
    Some(ChatPageData { gen, agent: agent_of(o.get("agent")), items: parse_chat_items(o.get("items").unwrap_or(&Value::Null)), older: count(o.get("older")) })
}

pub fn parse_chat_poll(raw: &Value) -> Option<ChatPoll> {
    let o = raw.as_object()?;
    if o.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    if o.get("reset") == Some(&Value::Bool(true)) {
        return Some(ChatPoll::Reset { reset: true });
    }
    let gen = o.get("gen")?.as_str()?.to_string();
    Some(ChatPoll::Items { reset: false, gen, items: parse_chat_items(o.get("items").unwrap_or(&Value::Null)) })
}

fn upsert_all(into: &mut BTreeMap<String, ChatItem>, items: &[ChatItem]) {
    for item in items {
        if into.get(&item.id).is_none_or(|prev| item.rev >= prev.rev) {
            into.insert(item.id.clone(), item.clone());
        }
    }
}

pub fn apply_page(log: &ChatLog, page: &ChatPageData, older: bool) -> ChatLog {
    let agent = page.agent.clone().or_else(|| log.agent.clone());
    if log.gen.as_deref() != Some(page.gen.as_str()) {
        let mut items = BTreeMap::new();
        upsert_all(&mut items, &page.items);
        return ChatLog { gen: Some(page.gen.clone()), agent, items, older: page.older };
    }
    let mut items = log.items.clone();
    upsert_all(&mut items, &page.items);
    let keep_older = !older && !log.items.is_empty();
    ChatLog { gen: log.gen.clone(), agent, items, older: if keep_older { log.older } else { page.older } }
}

pub fn apply_items(log: &ChatLog, gen: &str, items: &[ChatItem]) -> Applied {
    if log.gen.as_deref() != Some(gen) {
        return Applied { log: log.clone(), stale: true };
    }
    if items.is_empty() {
        return Applied { log: log.clone(), stale: false };
    }
    let mut next = log.items.clone();
    upsert_all(&mut next, items);
    Applied { log: ChatLog { items: next, ..log.clone() }, stale: false }
}

pub fn chat_view(log: &ChatLog) -> Vec<ChatItem> {
    let mut sorted: Vec<&ChatItem> = log.items.values().collect();
    sorted.sort_by(|a, b| a.seq.cmp(&b.seq).then_with(|| a.id.cmp(&b.id)));
    let mut out = Vec::new();
    let mut held: Vec<ChatItem> = Vec::new();
    for item in sorted {
        match item.body {
            ChatBody::Files { .. } | ChatBody::Plan { .. } => {
                held.push(item.clone());
                continue;
            }
            ChatBody::Me { .. } => flush(&mut out, &mut held),
            _ => {}
        }
        out.push(item.clone());
    }
    flush(&mut out, &mut held);
    out
}

fn flush(out: &mut Vec<ChatItem>, held: &mut Vec<ChatItem>) {
    held.sort_by_key(|i| !matches!(i.body, ChatBody::Plan { .. }));
    out.append(held);
}
