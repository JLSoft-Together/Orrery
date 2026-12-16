use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use core_desk::mcp::registry::{Bridge, Registry};
use core_desk::mcp::server::McpServer;
use serde_json::{json, Value};

use crate::core::HostCore;
use crate::sync::lock;
use crate::workspace::{Asked, Caller, WorkspaceAction};

pub const MCP_CONFIG_JSON: &str = r#"{"mcpServers":{"orrery":{"type":"http","url":"${ORRERY_API}/mcp","headers":{"Authorization":"Bearer ${ORRERY_TOKEN}"}}}}"#;
pub const CONFIG_FILE: &str = "orrery-mcp.json";
const RETRY_EVERY: Duration = Duration::from_secs(5);

pub struct McpLink {
    pub reg: Arc<Registry>,
    pub port: u16,
    pub config: Option<PathBuf>,
    _server: McpServer,
}

#[derive(Default)]
pub struct McpSlot {
    link: OnceLock<McpLink>,
    last_try: Mutex<Option<Instant>>,
}

pub fn retry_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|t| now.saturating_duration_since(t) >= RETRY_EVERY)
}

pub fn write_config(file: &Path) -> bool {
    if let Some(dir) = file.parent() {
        if std::fs::create_dir_all(dir).is_err() {
            return false;
        }
    }
    if std::fs::write(file, MCP_CONFIG_JSON).is_err() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600));
    }
    true
}

fn home() -> String {
    std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default()
}

fn unavailable() -> Value {
    json!({ "ok": false, "error": "unavailable" })
}

fn failed() -> Value {
    json!({ "ok": false, "error": "failed" })
}

pub struct WorkspaceBridge {
    core: Weak<HostCore>,
}

impl WorkspaceBridge {
    pub fn new(core: Weak<HostCore>) -> WorkspaceBridge {
        WorkspaceBridge { core }
    }
}

impl Bridge for WorkspaceBridge {
    fn ask(&self, action: &str, args: Value, pane: &str, timeout_ms: u64) -> Value {
        let Some(core) = self.core.upgrade() else { return unavailable() };
        let Some(action) = WorkspaceAction::parse(action) else { return failed() };
        let caller = Caller::Mcp { pane: pane.to_owned() };
        match core.workspace().ask(action, args, &caller, Duration::from_millis(timeout_ms)) {
            Asked::Reply(v) => v,
            Asked::Offline => unavailable(),
        }
    }

    fn desk(&self, channel: &str, call: Value) -> Value {
        let Some(core) = self.core.upgrade() else { return failed() };
        core.call_inside(channel, json!([call, { "deps": "native" }])).unwrap_or_else(|_| failed())
    }

    fn note(&self, note: Value) {
        if let Some(core) = self.core.upgrade() {
            core.post_to_serve(&note);
        }
    }
}

impl HostCore {
    pub fn mcp_enabled(&self) -> bool {
        self.mcp_on.load(Ordering::SeqCst)
    }

    pub fn start_mcp(self: &Arc<Self>) {
        self.mcp_on.store(true, Ordering::SeqCst);
        self.try_start_mcp();
    }

    pub fn mcp_link(self: &Arc<Self>) -> Option<&McpLink> {
        if let Some(l) = self.mcp.link.get() {
            return Some(l);
        }
        if !self.mcp_on.load(Ordering::SeqCst) {
            return None;
        }
        self.try_start_mcp();
        self.mcp.link.get()
    }

    fn try_start_mcp(self: &Arc<Self>) {
        if self.mcp.link.get().is_some() {
            return;
        }
        {
            let mut last = lock(&self.mcp.last_try);
            let now = Instant::now();
            if !retry_due(*last, now) {
                return;
            }
            *last = Some(now);
        }
        let file = self.data_dir.join(CONFIG_FILE);
        let config = write_config(&file).then_some(file);
        let reg = Registry::new(Arc::new(WorkspaceBridge::new(Arc::downgrade(self))), false, home(), Arc::new(core_desk::util::now_ms));
        let callers_reg = reg.clone();
        let callers: core_desk::mcp::server::Callers = Arc::new(move |token: &str| callers_reg.caller(token));
        match McpServer::start(callers, &self.version, false) {
            Ok(server) => {
                let port = server.port();
                let _ = self.mcp.link.set(McpLink { reg, port, config, _server: server });
            }
            Err(e) => eprintln!("[host] mcp server failed, retry on the next pane: {e}"),
        }
    }
}

#[cfg(feature = "e2e")]
mod e2e;

#[cfg(test)]
mod tests;
