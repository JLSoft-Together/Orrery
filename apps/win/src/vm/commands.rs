use parking_lot::Mutex;
use serde_json::json;

pub const ALIAS_MAX: usize = 80;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreCommand {
    Alias { id: String, alias: Option<String> },
    Dismiss { id: String },
    ToolSpans { since: String },
}

impl CoreCommand {
    pub fn to_json(&self) -> String {
        match self {
            CoreCommand::Alias { id, alias } => json!({"type": "terminal.alias", "terminalId": id, "alias": alias}),
            CoreCommand::Dismiss { id } => json!({"type": "terminal.dismiss", "terminalId": id}),
            CoreCommand::ToolSpans { since } => json!({"type": "toolSpans.get", "since": since}),
        }
        .to_string()
    }
}

pub fn clean_alias(raw: &str) -> Option<String> {
    let s: String = raw.chars().filter(|c| !c.is_control()).collect();
    let s = s.trim();
    (!s.is_empty()).then(|| s.chars().take(ALIAS_MAX).collect())
}

pub trait SessionCommands: Send + Sync {
    fn send(&self, cmd: CoreCommand) -> bool;
}

pub struct ChannelCommands {
    tx: async_channel::Sender<CoreCommand>,
}

impl ChannelCommands {
    pub fn pair() -> (ChannelCommands, async_channel::Receiver<CoreCommand>) {
        let (tx, rx) = async_channel::unbounded();
        (ChannelCommands { tx }, rx)
    }
}

impl SessionCommands for ChannelCommands {
    fn send(&self, cmd: CoreCommand) -> bool {
        self.tx.try_send(cmd).is_ok()
    }
}

#[derive(Default)]
pub struct RecordingCommands {
    sent: Mutex<Vec<CoreCommand>>,
}

impl RecordingCommands {
    pub fn sent(&self) -> Vec<CoreCommand> {
        self.sent.lock().clone()
    }
}

impl SessionCommands for RecordingCommands {
    fn send(&self, cmd: CoreCommand) -> bool {
        self.sent.lock().push(cmd);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_and_alias_rules() {
        let a = CoreCommand::Alias { id: "t1".into(), alias: clean_alias("  Fix\u{7} rail  ") };
        let v: serde_json::Value = serde_json::from_str(&a.to_json()).unwrap_or_default();
        assert_eq!(v, json!({"type": "terminal.alias", "terminalId": "t1", "alias": "Fix rail"}));
        let v: serde_json::Value = serde_json::from_str(&CoreCommand::Alias { id: "t".into(), alias: clean_alias("   ") }.to_json()).unwrap_or_default();
        assert_eq!(v["alias"], serde_json::Value::Null);
        assert!(CoreCommand::Dismiss { id: "x".into() }.to_json().contains("terminal.dismiss"));
        assert_eq!(clean_alias(&"x".repeat(200)).map(|s| s.len()), Some(ALIAS_MAX));
        let (c, rx) = ChannelCommands::pair();
        assert!(c.send(CoreCommand::ToolSpans { since: "s".into() }));
        assert_eq!(rx.try_recv().ok(), Some(CoreCommand::ToolSpans { since: "s".into() }));
    }
}
