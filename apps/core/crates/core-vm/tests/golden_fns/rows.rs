use core_store::model::TerminalStatus;
use core_vm::derive::groups::SessionLike;
use core_vm::derive::timeline::TreeNode;
use serde_json::Value;

pub struct Row(pub Value);

impl Row {
    fn s(&self, k: &str) -> Option<&str> {
        self.0.get(k).and_then(Value::as_str)
    }
}

impl SessionLike for Row {
    fn id(&self) -> &str {
        self.s("id").unwrap_or("")
    }
    fn status(&self) -> TerminalStatus {
        serde_json::from_value(self.0.get("status").cloned().unwrap_or(Value::Null)).unwrap_or(TerminalStatus::Unknown)
    }
    fn title(&self) -> &str {
        self.s("title").unwrap_or("")
    }
    fn alias(&self) -> Option<&str> {
        self.s("alias")
    }
    fn started_at(&self) -> Option<&str> {
        self.s("startedAt")
    }
    fn last_activity_at(&self) -> Option<&str> {
        self.s("lastActivityAt")
    }
    fn ended_at(&self) -> Option<&str> {
        self.s("endedAt")
    }
    fn status_since(&self) -> Option<&str> {
        self.s("statusSince")
    }
    fn waiting_for(&self) -> Option<&str> {
        self.s("waitingFor")
    }
    fn cwd(&self) -> Option<&str> {
        self.s("cwd")
    }
}

impl TreeNode for Row {
    fn node_id(&self) -> &str {
        self.s("id").unwrap_or("")
    }
    fn parent(&self) -> Option<&str> {
        self.s("parentId")
    }
    fn is_main(&self) -> bool {
        self.s("role") == Some("main")
    }
}

impl serde::Serialize for Row {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

pub fn rows(args: &[Value], i: usize) -> Result<Vec<Row>, String> {
    match args.get(i) {
        Some(Value::Array(a)) => Ok(a.iter().cloned().map(Row).collect()),
        other => Err(format!("arg {i}: expected array, got {other:?}")),
    }
}
