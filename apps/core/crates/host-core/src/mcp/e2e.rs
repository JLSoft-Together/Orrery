use std::sync::atomic::{AtomicU64, Ordering};

use core_desk::mcp::rpc::handle_mcp;

use super::*;

pub const PANE: &str = "e2e-mcp";

static TOKENS: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());
static CALLS: AtomicU64 = AtomicU64::new(0);

fn caller_token(link: &McpLink) -> String {
    let key = Arc::as_ptr(&link.reg) as usize;
    let mut slots = lock(&TOKENS);
    let known = slots.iter().position(|(k, _)| *k == key);
    if let Some(i) = known {
        if link.reg.mcp_state(PANE).is_some() {
            return slots[i].1.clone();
        }
        slots.remove(i);
    }
    link.reg.removed(PANE);
    let token = link.reg.add(PANE, "shell", &home(), None, None);
    link.reg.spawned(PANE, std::process::id());
    slots.push((key, token.clone()));
    token
}

impl HostCore {
    pub fn e2e_mcp(self: &Arc<Self>, tool: &str, args: Value) -> Result<Value, String> {
        let link = self.mcp_link().ok_or_else(|| "mcp server is off".to_owned())?;
        let token = caller_token(link);
        let host = link.reg.caller(&token).ok_or_else(|| "mcp caller is gone".to_owned())?;
        let id = CALLS.fetch_add(1, Ordering::SeqCst) + 1;
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": args } });
        let (_, reply) = handle_mcp(&msg, host.as_ref(), &self.version, false);
        let reply = reply.ok_or_else(|| "mcp gave no reply".to_owned())?;
        if let Some(e) = reply.get("error") {
            return Err(e.get("message").and_then(Value::as_str).unwrap_or("mcp error").to_owned());
        }
        let result = reply.get("result").cloned().unwrap_or(Value::Null);
        Ok(result.get("structuredContent").cloned().unwrap_or(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ShellKind;
    use crate::testing::{temp_core, FakeUi, FakeWorkspace};
    use crate::workspace::WorkspaceAction;

    fn started(name: &str) -> (Arc<HostCore>, Arc<FakeWorkspace>, PathBuf) {
        let (core, dir) = temp_core(name);
        let ws = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionList, json!({ "ok": true, "tool": "list_sessions", "sessions": [] })));
        core.attach(Arc::new(FakeUi::new()), ShellKind::Page(ws.clone()));
        core.start_mcp();
        (core, ws, dir)
    }

    #[test]
    fn a_tool_call_reaches_the_workspace_and_returns_structured_content() {
        let (core, ws, dir) = started("e2e-mcp-list");
        let out = core.e2e_mcp("list_sessions", json!({})).unwrap();
        assert_eq!(out, json!({ "ok": true, "sessions": [] }));
        assert_eq!(ws.calls().len(), 1);
        core.e2e_mcp("list_sessions", json!({})).unwrap();
        assert_eq!(ws.calls()[0].caller, ws.calls()[1].caller);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_unknown_tool_is_an_error_and_a_failing_tool_is_a_reply() {
        let (core, _ws, dir) = started("e2e-mcp-unknown");
        assert!(core.e2e_mcp("no_such_tool", json!({})).is_err());
        let out = core.e2e_mcp("send_to_session", json!({ "session": "" })).unwrap();
        assert_eq!(out["ok"], json!(false));
        let _ = std::fs::remove_dir_all(dir);
    }
}
