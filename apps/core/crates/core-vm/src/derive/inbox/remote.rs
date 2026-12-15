use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{group_rank, inbox_group_of, InboxItem, InboxReason};
use crate::entities::parse_ms;
use crate::js::cut_utf16;

pub const REMOTE_INBOX_TEXT_MAX: usize = 120;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteInbox {
    pub reason: InboxReason,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<String>,
}

pub fn parse_remote_inbox(value: &Value) -> Option<RemoteInbox> {
    let v = value.as_object()?;
    let reason = InboxReason::parse(v.get("reason")?.as_str()?)?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(|s| cut_utf16(s, REMOTE_INBOX_TEXT_MAX).to_string());
    Some(RemoteInbox { reason, since: text("since"), file: text("file"), peer: text("peer") })
}

pub trait InboxSortable {
    fn reason(&self) -> InboxReason;
    fn since(&self) -> Option<&str>;
}

impl InboxSortable for RemoteInbox {
    fn reason(&self) -> InboxReason {
        self.reason
    }
    fn since(&self) -> Option<&str> {
        self.since.as_deref()
    }
}

impl InboxSortable for InboxItem {
    fn reason(&self) -> InboxReason {
        self.reason
    }
    fn since(&self) -> Option<&str> {
        self.since.as_deref()
    }
}

pub(super) fn at<T: InboxSortable>(i: &T) -> f64 {
    match i.since().map(parse_ms) {
        Some(ms) if ms != 0.0 && !ms.is_nan() => ms,
        _ => f64::INFINITY,
    }
}

pub fn sort_inbox<T: InboxSortable + Clone>(items: &[T]) -> Vec<T> {
    let mut out = items.to_vec();
    out.sort_by(|a, b| group_rank(inbox_group_of(a.reason())).cmp(&group_rank(inbox_group_of(b.reason()))).then_with(|| super::by_since(at(a), at(b))));
    out
}
