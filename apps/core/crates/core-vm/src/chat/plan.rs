use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::model::{count, text, ChatBody};

pub const PLAN_SOURCES: [&str; 3] = ["desktop", "todo", "task"];
pub const PLAN_STATUSES: [&str; 3] = ["done", "active", "pending"];
pub const PLAN_ITEMS_MAX: usize = 30;
pub const PLAN_TEXT_MAX: usize = 160;
pub const PLAN_RECAP_MAX: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatPlanItem {
    pub text: String,
    pub status: String,
}

fn parse_plan_item(raw: &Value) -> Option<ChatPlanItem> {
    let o = raw.as_object()?;
    let text = text(o.get("text"), PLAN_TEXT_MAX).filter(|t| !t.trim().is_empty())?;
    let status = o.get("status").and_then(Value::as_str).filter(|s| PLAN_STATUSES.contains(s)).unwrap_or("pending").to_string();
    Some(ChatPlanItem { text, status })
}

fn small(v: Option<&Value>) -> Option<u32> {
    count(v).map(|n| n.min(u64::from(u32::MAX)) as u32)
}

pub(super) fn parse_plan(o: &serde_json::Map<String, Value>) -> ChatBody {
    let items: Vec<ChatPlanItem> = o.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(parse_plan_item).take(PLAN_ITEMS_MAX).collect()).unwrap_or_default();
    let total = small(o.get("total")).unwrap_or(0).max(items.len() as u32);
    let listed = items.iter().filter(|i| i.status == "done").count() as u32;
    let done = small(o.get("done")).unwrap_or(listed).min(total);
    let source = o.get("source").and_then(Value::as_str).filter(|s| PLAN_SOURCES.contains(s)).unwrap_or("desktop").to_string();
    ChatBody::Plan { source, items, done, total, recap: text(o.get("recap"), PLAN_RECAP_MAX).filter(|t| !t.trim().is_empty()), subagents_running: small(o.get("subagents_running")).unwrap_or(0) }
}
