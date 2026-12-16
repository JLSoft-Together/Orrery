use super::bridge::{Job, Work, submit};
use e2e_host::{BoxFuture, Ops};
use e2e_proto::{Cmd, ErrorBody, ErrorCode, PhoneSeed, TelegramSeed, WorkspaceSeed};
use serde_json::{Value, json};

pub struct WinOps {
    jobs: async_channel::Sender<Job>,
}

impl WinOps {
    pub fn new(jobs: async_channel::Sender<Job>) -> WinOps {
        WinOps { jobs }
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, ErrorBody> + Send + 'static) -> Result<T, ErrorBody> {
    tokio::task::spawn_blocking(f).await.map_err(|e| ErrorBody::new(ErrorCode::Timeout, format!("op task failed: {e}")))?
}

pub fn map_mcp_error(message: &str) -> ErrorBody {
    if message.starts_with("mcp ") { ErrorBody::unsupported(message.to_owned()) } else { ErrorBody::bad_args(message.to_owned()) }
}

#[cfg(feature = "host")]
pub fn mcp_call(tool: &str, args: Value) -> Result<Value, ErrorBody> {
    let core = crate::window::visibility::live_core().ok_or_else(|| ErrorBody::unsupported("core is not running"))?;
    core.e2e_mcp(tool, args).map_err(|e| map_mcp_error(&e))
}

#[cfg(not(feature = "host"))]
pub fn mcp_call(_tool: &str, _args: Value) -> Result<Value, ErrorBody> {
    Err(ErrorBody::unsupported("mcp needs the host feature"))
}

pub fn is_agent(agent: Option<&str>) -> bool {
    agent.is_some_and(|a| a != "shell")
}

pub fn agent_of_session(list: &Value, session: &str) -> Option<String> {
    let rows = list.get("sessions")?.as_array()?;
    let row = rows.iter().find(|r| r.get("sessionId").and_then(Value::as_str) == Some(session))?;
    row.get("agent").and_then(Value::as_str).map(str::to_owned)
}

pub fn mcp_targets_agent(cmd: &Cmd) -> bool {
    let Cmd::Mcp { tool, args } = cmd else { return false };
    match tool.as_str() {
        "open_session" => args.get("submit") == Some(&json!(true)) && is_agent(Some(args.get("agent").and_then(Value::as_str).unwrap_or("claude"))),
        "send_to_session" => {
            let Some(session) = args.get("session").and_then(Value::as_str) else { return false };
            let Ok(list) = mcp_call("list_sessions", json!({})) else { return false };
            is_agent(agent_of_session(&list, session).as_deref())
        }
        _ => false,
    }
}

impl Ops for WinOps {
    fn open_link(&self, url: String) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async move {
            blocking(move || crate::boot::single::deliver_link(&url).map(|()| json!({})).map_err(ErrorBody::bad_args)).await
        })
    }

    fn second_instance(&self, args: Vec<String>) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async move { blocking(move || Ok(json!({"exited": true, "code": crate::boot::single::forward_second(&args)}))).await })
    }

    fn mcp(&self, tool: String, args: Value) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async move { blocking(move || mcp_call(&tool, args)).await })
    }

    fn seed_telegram(&self, _seed: TelegramSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async { Err(ErrorBody::unsupported("seed telegram: the Bot API base URL is a const in core-desk, no loopback override")) })
    }

    fn seed_phone(&self, _seed: PhoneSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async { Err(ErrorBody::unsupported("seed phone: no loopback relay and pairing hook in host-core")) })
    }

    fn seed_workspace(&self, seed: WorkspaceSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        let jobs = self.jobs.clone();
        Box::pin(async move { submit(&jobs, Work::SeedWorkspace(seed)).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mcp(tool: &str, args: Value) -> Cmd {
        Cmd::Mcp { tool: tool.into(), args }
    }

    #[test]
    fn open_session_submit_is_gated_for_agents_only() {
        assert!(mcp_targets_agent(&mcp("open_session", json!({"submit": true}))));
        assert!(mcp_targets_agent(&mcp("open_session", json!({"submit": true, "agent": "codex"}))));
        assert!(!mcp_targets_agent(&mcp("open_session", json!({"submit": true, "agent": "shell"}))));
        assert!(!mcp_targets_agent(&mcp("open_session", json!({"submit": false}))));
        assert!(!mcp_targets_agent(&mcp("open_session", json!({}))));
    }

    #[test]
    fn other_tools_and_commands_are_not_gated() {
        assert!(!mcp_targets_agent(&mcp("list_sessions", json!({}))));
        assert!(!mcp_targets_agent(&mcp("send_to_session", json!({}))));
        assert!(!mcp_targets_agent(&Cmd::Text { id: "x".into() }));
    }

    #[test]
    fn a_session_row_decides_agent_or_shell() {
        let list = json!({"ok": true, "sessions": [{"sessionId": "a", "agent": "claude"}, {"sessionId": "b", "agent": "shell"}]});
        assert_eq!(agent_of_session(&list, "a").as_deref(), Some("claude"));
        assert!(is_agent(agent_of_session(&list, "a").as_deref()));
        assert!(!is_agent(agent_of_session(&list, "b").as_deref()));
        assert!(!is_agent(agent_of_session(&list, "missing").as_deref()));
    }

    #[test]
    fn mcp_errors_map_to_codes() {
        assert_eq!(map_mcp_error("mcp server is off").code, ErrorCode::Unsupported);
        assert_eq!(map_mcp_error("Unknown tool").code, ErrorCode::BadArgs);
    }

    #[cfg(feature = "host")]
    #[test]
    fn mcp_without_a_core_is_unsupported() {
        assert_eq!(mcp_call("list_sessions", json!({})).unwrap_err().code, ErrorCode::Unsupported);
    }
}
