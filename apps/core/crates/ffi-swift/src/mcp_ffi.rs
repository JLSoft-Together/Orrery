use std::sync::Arc;

use core_vm::workspace::pane_state::{mcp_missing_for, McpFacts};

use crate::handle::CoreHandle;

fn missing(preset: &str, facts: Option<McpFacts>) -> bool {
    facts.is_some_and(|f| mcp_missing_for(preset, &f))
}

#[uniffi::export]
pub fn mcp_pane_missing(core: Arc<CoreHandle>, pty_id: String, preset: String) -> bool {
    missing(&preset, host_core::facade::mcp_pane_facts(core.host(), &pty_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::workspace::pane_state::MCP_GRACE_MS;

    fn facts(has_token: bool, called: bool, age_ms: u64) -> Option<McpFacts> {
        Some(McpFacts { has_token, called, age_ms })
    }

    #[test]
    fn server_off_never_flags() {
        assert!(!missing("claude", None));
    }

    #[test]
    fn grace_then_flag_and_called_clears() {
        assert!(!missing("claude", facts(true, false, MCP_GRACE_MS - 1)));
        assert!(missing("claude", facts(true, false, MCP_GRACE_MS)));
        assert!(!missing("codex", facts(true, true, MCP_GRACE_MS * 4)));
    }

    #[test]
    fn unknown_pty_is_not_flagged_and_presets_are_filtered() {
        assert!(!missing("codex", None));
        assert!(missing("codex", facts(false, false, 0)));
        assert!(!missing("shell", facts(false, false, 0)));
        assert!(!missing("deepseek", facts(true, false, MCP_GRACE_MS * 2)));
    }
}
