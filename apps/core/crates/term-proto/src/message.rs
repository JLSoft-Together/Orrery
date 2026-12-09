use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum ServerMsg {
    Gone,
    Exit { code: i64 },
    Error { message: String },
    Cwd(Option<String>),
    Branch(Option<String>),
    Owners(Value),
    CmdStart { command: String },
    CmdEnd { command: String, code: i64, ms: u64, cwd: Option<String> },
}

impl ServerMsg {
    pub fn to_value(&self) -> Value {
        match self {
            ServerMsg::Gone => json!({ "t": "gone" }),
            ServerMsg::Exit { code } => json!({ "t": "exit", "code": code }),
            ServerMsg::Error { message } => json!({ "t": "error", "message": message }),
            ServerMsg::Cwd(cwd) => json!({ "t": "cwd", "cwd": cwd }),
            ServerMsg::Branch(branch) => json!({ "t": "branch", "branch": branch }),
            ServerMsg::Owners(owners) => json!({ "t": "owners", "owners": owners }),
            ServerMsg::CmdStart { command } => json!({ "t": "cmd", "phase": "start", "command": command }),
            ServerMsg::CmdEnd { command, code, ms, cwd } => {
                let mut o = json!({ "t": "cmd", "phase": "end", "command": command, "code": code, "ms": ms });
                if let Some(dir) = cwd {
                    o["cwd"] = json!(dir);
                }
                o
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_match_the_wire_format() {
        assert_eq!(ServerMsg::Gone.to_value(), json!({ "t": "gone" }));
        assert_eq!(ServerMsg::Exit { code: 3 }.to_value(), json!({ "t": "exit", "code": 3 }));
        assert_eq!(ServerMsg::Error { message: "spawn".into() }.to_value(), json!({ "t": "error", "message": "spawn" }));
        assert_eq!(ServerMsg::Cwd(None).to_value(), json!({ "t": "cwd", "cwd": null }));
        assert_eq!(ServerMsg::Branch(Some("main".into())).to_value(), json!({ "t": "branch", "branch": "main" }));
        assert_eq!(ServerMsg::Owners(json!({})).to_value(), json!({ "t": "owners", "owners": {} }));
        assert_eq!(ServerMsg::CmdStart { command: "ls".into() }.to_value(), json!({ "t": "cmd", "phase": "start", "command": "ls" }));
    }

    #[test]
    fn cmd_end_adds_cwd_only_when_known() {
        let with = ServerMsg::CmdEnd { command: "x".into(), code: 1, ms: 5, cwd: Some("/w".into()) }.to_value();
        assert_eq!(with, json!({ "t": "cmd", "phase": "end", "command": "x", "code": 1, "ms": 5, "cwd": "/w" }));
        let without = ServerMsg::CmdEnd { command: "x".into(), code: 1, ms: 5, cwd: None }.to_value();
        assert_eq!(without, json!({ "t": "cmd", "phase": "end", "command": "x", "code": 1, "ms": 5 }));
    }
}
