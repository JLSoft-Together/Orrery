use std::sync::Arc;

use core_serve::{TapError, TrustedTap};
use core_store::ServerMessage;
use serde_json::{json, Value};

pub type Listener = Arc<dyn Fn(Arc<ServerMessage>) + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmError {
    Denied,
    Invalid,
    Stopped,
}

impl std::fmt::Display for VmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VmError::Denied => write!(f, "message type is not allowed"),
            VmError::Invalid => write!(f, "message is not a valid client message"),
            VmError::Stopped => write!(f, "the monitor pump has stopped"),
        }
    }
}

impl std::error::Error for VmError {}

impl From<TapError> for VmError {
    fn from(e: TapError) -> Self {
        match e {
            TapError::Denied => VmError::Denied,
            TapError::Invalid => VmError::Invalid,
        }
    }
}

pub trait PumpSource: Send + Sync + 'static {
    fn attach(&self, listener: Listener) -> (ServerMessage, Box<dyn Send>);

    fn resync(&self) -> Option<ServerMessage>;

    fn send(&self, msg: Value, reply: Listener) -> Result<(), VmError>;
}

type Tap = TrustedTap;

fn parse(text: &str) -> Option<ServerMessage> {
    serde_json::from_str(text).ok()
}

impl PumpSource for Tap {
    fn attach(&self, listener: Listener) -> (ServerMessage, Box<dyn Send>) {
        let (snapshot, guard) = self.attach_typed(move |m| listener(m));
        (snapshot, Box::new(guard))
    }

    fn resync(&self) -> Option<ServerMessage> {
        match Tap::send(self, json!({ "type": "resync" }), |_| {}) {
            Ok(Some(text)) => parse(&text),
            _ => Some(self.snapshot_message()),
        }
    }

    fn send(&self, msg: Value, reply: Listener) -> Result<(), VmError> {
        let back = move |text: Arc<str>| {
            if let Some(m) = parse(&text) {
                reply(Arc::new(m));
            }
        };
        Tap::send(self, msg, back)?;
        Ok(())
    }
}
