use crate::error::ErrorBody;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTO_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WaitCond {
    Idle { idle: u64 },
    Metric { metric: String, op: String, value: f64 },
    Node(NodeCond),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodeCond {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", content = "args", rename_all_fields = "camelCase")]
pub enum Cmd {
    #[serde(rename = "hello")]
    Hello { client: String, proto: u32 },
    #[serde(rename = "tree")]
    Tree {
        #[serde(default)]
        root: Option<String>,
        #[serde(default)]
        depth: Option<u32>,
        #[serde(default)]
        visible: Option<bool>,
    },
    #[serde(rename = "find")]
    Find {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        role: Option<String>,
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        within: Option<String>,
        #[serde(default)]
        all: bool,
    },
    #[serde(rename = "click")]
    Click {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        node: Option<String>,
        #[serde(default)]
        button: Option<String>,
        #[serde(default)]
        count: Option<u32>,
        #[serde(default)]
        mods: Vec<String>,
    },
    #[serde(rename = "type")]
    Type {
        text: String,
        #[serde(default)]
        id: Option<String>,
    },
    #[serde(rename = "key")]
    Key {
        combo: String,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        os: bool,
    },
    #[serde(rename = "scroll")]
    Scroll {
        id: String,
        #[serde(default)]
        dx: f64,
        #[serde(default)]
        dy: f64,
        #[serde(default)]
        to: Option<String>,
    },
    #[serde(rename = "text")]
    Text { id: String },
    #[serde(rename = "screenshot")]
    Screenshot {
        target: String,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        scale: Option<f64>,
        name: String,
    },
    #[serde(rename = "waitFor")]
    WaitFor { cond: WaitCond, timeout_ms: u64 },
    #[serde(rename = "metrics")]
    Metrics {
        #[serde(default)]
        window: Option<u64>,
    },
    #[serde(rename = "prefs.get")]
    PrefsGet { key: String },
    #[serde(rename = "prefs.set")]
    PrefsSet { key: String, value: Value },
    #[serde(rename = "seed")]
    Seed {
        fixture: String,
        #[serde(default)]
        args: Value,
    },
    #[serde(rename = "window")]
    Window {
        op: String,
        #[serde(default)]
        w: Option<u32>,
        #[serde(default)]
        h: Option<u32>,
    },
    #[serde(rename = "terminal.text")]
    TerminalText {
        pane_id: String,
        #[serde(default)]
        from: Option<i64>,
        #[serde(default)]
        to: Option<i64>,
    },
    #[serde(rename = "terminal.grid")]
    TerminalGrid { pane_id: String },
    #[serde(rename = "terminal.feed")]
    TerminalFeed {
        pane_id: String,
        base64: String,
        #[serde(default)]
        steps: Option<u32>,
    },
    #[serde(rename = "latency.key")]
    LatencyKey { pane_id: String, text: String, n: u32 },
    #[serde(rename = "app")]
    App {
        op: String,
        #[serde(default, rename = "where")]
        at: Option<String>,
        #[serde(default)]
        ms: Option<u64>,
    },
    #[serde(rename = "ime.replay")]
    ImeReplay {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        pane_id: Option<String>,
        script: Value,
    },
    #[serde(rename = "vm")]
    Vm { slice: String },
    #[serde(rename = "menu")]
    Menu { path: Vec<String> },
    #[serde(rename = "status-item")]
    StatusItem {
        op: String,
        #[serde(default)]
        id: Option<String>,
    },
    #[serde(rename = "answer")]
    Answer { dialog: String, value: Value },
    #[serde(rename = "notify-log")]
    NotifyLog {
        #[serde(default)]
        since: Option<u64>,
    },
    #[serde(rename = "toast-reply")]
    ToastReply {
        id: String,
        text: String,
        #[serde(default)]
        op: Option<String>,
    },
    #[serde(rename = "mcp")]
    Mcp {
        tool: String,
        #[serde(default)]
        args: Value,
    },
}

pub const CMD_NAMES: [&str; 28] = [
    "hello", "tree", "find", "click", "type", "key", "scroll", "text", "screenshot", "waitFor", "metrics", "prefs.get",
    "prefs.set", "seed", "window", "terminal.text", "terminal.grid", "terminal.feed", "latency.key", "app", "ime.replay",
    "vm", "menu", "status-item", "answer", "notify-log", "toast-reply", "mcp",
];

impl Cmd {
    pub fn name(&self) -> &'static str {
        match self {
            Cmd::Hello { .. } => "hello",
            Cmd::Tree { .. } => "tree",
            Cmd::Find { .. } => "find",
            Cmd::Click { .. } => "click",
            Cmd::Type { .. } => "type",
            Cmd::Key { .. } => "key",
            Cmd::Scroll { .. } => "scroll",
            Cmd::Text { .. } => "text",
            Cmd::Screenshot { .. } => "screenshot",
            Cmd::WaitFor { .. } => "waitFor",
            Cmd::Metrics { .. } => "metrics",
            Cmd::PrefsGet { .. } => "prefs.get",
            Cmd::PrefsSet { .. } => "prefs.set",
            Cmd::Seed { .. } => "seed",
            Cmd::Window { .. } => "window",
            Cmd::TerminalText { .. } => "terminal.text",
            Cmd::TerminalGrid { .. } => "terminal.grid",
            Cmd::TerminalFeed { .. } => "terminal.feed",
            Cmd::LatencyKey { .. } => "latency.key",
            Cmd::App { .. } => "app",
            Cmd::ImeReplay { .. } => "ime.replay",
            Cmd::Vm { .. } => "vm",
            Cmd::Menu { .. } => "menu",
            Cmd::StatusItem { .. } => "status-item",
            Cmd::Answer { .. } => "answer",
            Cmd::NotifyLog { .. } => "notify-log",
            Cmd::ToastReply { .. } => "toast-reply",
            Cmd::Mcp { .. } => "mcp",
        }
    }

    pub fn sends_input(&self) -> bool {
        match self {
            Cmd::Mcp { tool, args } => {
                tool == "send_to_session" || (tool == "open_session" && args.get("submit").and_then(Value::as_bool) == Some(true))
            }
            _ => matches!(self, Cmd::Type { .. } | Cmd::Key { .. } | Cmd::TerminalFeed { .. } | Cmd::LatencyKey { .. } | Cmd::ImeReplay { .. }),
        }
    }

    pub fn masks_result(&self) -> bool {
        matches!(
            self,
            Cmd::Tree { .. }
                | Cmd::Find { .. }
                | Cmd::Text { .. }
                | Cmd::TerminalText { .. }
                | Cmd::TerminalGrid { .. }
                | Cmd::PrefsGet { .. }
                | Cmd::Vm { .. }
                | Cmd::NotifyLog { .. }
                | Cmd::Mcp { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    #[serde(flatten)]
    pub cmd: Cmd,
}

impl Request {
    pub fn parse(text: &str) -> Result<Request, (Option<u64>, ErrorBody)> {
        let mut raw: Value = serde_json::from_str(text).map_err(|e| (None, ErrorBody::bad_args(format!("json: {e}"))))?;
        let id = raw.get("id").and_then(Value::as_u64);
        let Some(name) = raw.get("cmd").and_then(Value::as_str).map(str::to_owned) else {
            return Err((id, ErrorBody::bad_args("missing cmd")));
        };
        if id.is_none() {
            return Err((None, ErrorBody::bad_args("missing id")));
        }
        if !CMD_NAMES.contains(&name.as_str()) {
            return Err((id, ErrorBody::unsupported(format!("unknown cmd {name}"))));
        }
        if let Some(obj) = raw.as_object_mut() {
            obj.entry("args").or_insert_with(|| Value::Object(Default::default()));
        }
        serde_json::from_value(raw).map_err(|e| (id, ErrorBody::bad_args(format!("{name}: {e}"))))
    }
}
