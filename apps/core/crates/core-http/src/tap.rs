use std::sync::Arc;

use serde_json::Value;

use core_store::model::TerminalStatus;
use core_store::ServerMessage;

use crate::client::{parse_client_message, ClientMessage};
use crate::server::{MessageHook, StoreHandle};
use crate::ws::{ClientContext, Clients, TapFn, TypedTapFn};

pub const TAP_CLIENT_ID: u64 = u64::MAX;

pub const TAP_ALLOWED: [&str; 11] = [
    "terminal.alias",
    "terminal.note",
    "terminal.snooze",
    "terminal.dismiss",
    "history.get",
    "timeline.get",
    "heatmap.get",
    "toolstats.get",
    "toolSpans.get",
    "tool-spans.get",
    "resync",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapError {
    Denied,
    Invalid,
}

impl std::fmt::Display for TapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TapError::Denied => write!(f, "message type is not allowed through the tap"),
            TapError::Invalid => write!(f, "message is not a valid client message"),
        }
    }
}

impl std::error::Error for TapError {}

pub struct TapGuard {
    clients: Arc<Clients>,
    id: u64,
}

impl Drop for TapGuard {
    fn drop(&mut self) {
        self.clients.remove_tap(self.id);
    }
}

#[derive(Clone)]
pub struct StoreTap {
    store: StoreHandle,
    clients: Arc<Clients>,
    on_message: Option<MessageHook>,
    client_id: u64,
}

fn snapshot_text(store: &mut core_store::Store) -> String {
    serde_json::to_string(&store.snapshot_message()).unwrap_or_default()
}

impl StoreTap {
    pub(crate) fn new(store: StoreHandle, clients: Arc<Clients>, on_message: Option<MessageHook>) -> StoreTap {
        StoreTap { store, clients, on_message, client_id: TAP_CLIENT_ID }
    }

    pub fn snapshot(&self) -> String {
        self.store.with(snapshot_text)
    }

    pub fn terminal(&self, id: &str) -> Option<Value> {
        self.store.with(|s| s.get_terminal(id).and_then(|t| serde_json::to_value(t).ok()))
    }

    pub fn subscribe(&self, f: impl Fn(Arc<str>) + Send + Sync + 'static) -> TapGuard {
        let id = self.clients.add_tap(Arc::new(f) as TapFn);
        TapGuard { clients: self.clients.clone(), id }
    }

    pub fn attach(&self, f: impl Fn(Arc<str>) + Send + Sync + 'static) -> (String, TapGuard) {
        let f: TapFn = Arc::new(f);
        self.store.with(|s| {
            let snapshot = snapshot_text(s);
            let id = self.clients.add_tap(f);
            (snapshot, TapGuard { clients: self.clients.clone(), id })
        })
    }

    pub fn snapshot_message(&self) -> ServerMessage {
        self.store.with(|s| s.snapshot_message())
    }

    pub fn attach_typed(&self, f: impl Fn(Arc<ServerMessage>) + Send + Sync + 'static) -> (ServerMessage, TapGuard) {
        let f: TypedTapFn = Arc::new(f);
        self.store.with(|s| {
            let snapshot = s.snapshot_message();
            let id = self.clients.add_typed_tap(f);
            (snapshot, TapGuard { clients: self.clients.clone(), id })
        })
    }

    pub fn send(&self, msg: Value, reply: impl Fn(Arc<str>) + Send + Sync + 'static) -> Result<Option<String>, TapError> {
        let kind = msg.get("type").and_then(Value::as_str).ok_or(TapError::Invalid)?;
        if !TAP_ALLOWED.contains(&kind) {
            return Err(TapError::Denied);
        }
        self.dispatch(msg, reply)
    }

    fn dispatch(&self, mut msg: Value, reply: impl Fn(Arc<str>) + Send + Sync + 'static) -> Result<Option<String>, TapError> {
        if msg.get("type").and_then(Value::as_str) == Some("tool-spans.get") {
            msg["type"] = Value::from("toolSpans.get");
        }
        let parsed = parse_client_message(&msg).ok_or(TapError::Invalid)?;
        if parsed == ClientMessage::Resync {
            return Ok(Some(self.snapshot()));
        }
        if let Some(hook) = &self.on_message {
            let ctx = ClientContext::callback(Arc::new(reply), self.clients.len(), self.client_id);
            hook(parsed, &ctx);
        }
        Ok(None)
    }
}

#[derive(Clone)]
pub struct TrustedTap {
    tap: StoreTap,
}

impl TrustedTap {
    pub fn turn_of(&self, id: &str) -> Option<(TerminalStatus, Option<String>)> {
        self.tap.store.with(|s| s.get_terminal(id).map(|t| (t.status, t.status_since.clone())))
    }

    pub(crate) fn new(tap: StoreTap) -> TrustedTap {
        TrustedTap { tap }
    }

    pub fn filtered(&self) -> StoreTap {
        self.tap.clone()
    }

    pub fn snapshot(&self) -> String {
        self.tap.snapshot()
    }

    pub fn attach(&self, f: impl Fn(Arc<str>) + Send + Sync + 'static) -> (String, TapGuard) {
        self.tap.attach(f)
    }

    pub fn snapshot_message(&self) -> ServerMessage {
        self.tap.snapshot_message()
    }

    pub fn attach_typed(&self, f: impl Fn(Arc<ServerMessage>) + Send + Sync + 'static) -> (ServerMessage, TapGuard) {
        self.tap.attach_typed(f)
    }

    pub fn send(&self, msg: Value, reply: impl Fn(Arc<str>) + Send + Sync + 'static) -> Result<Option<String>, TapError> {
        self.tap.dispatch(msg, reply)
    }
}
