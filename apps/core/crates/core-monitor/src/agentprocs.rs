use crate::codex::process::{list_codex_processes, CodexProcess};

pub trait AgentProcs: Send + Sync {
    fn codex(&self) -> Option<Vec<CodexProcess>>;
}

pub struct SystemProcs;

impl AgentProcs for SystemProcs {
    fn codex(&self) -> Option<Vec<CodexProcess>> {
        list_codex_processes()
    }
}
