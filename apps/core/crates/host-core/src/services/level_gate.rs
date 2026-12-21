use core_vm::derive::inbox::InboxReason;
use core_vm::notify::level::{level_allows, level_for, parse_levels};

use super::facts::KEY_LEVELS;
use crate::core::HostCore;
use crate::toast::{tag_of, Toast};

pub fn decide(raw: Option<&str>, cwd: Option<&str>, kind: &str, permission: bool) -> bool {
    let map = parse_levels(raw);
    if map.is_empty() {
        return true;
    }
    let kind = if kind == "waiting" && permission { "security" } else { kind };
    level_allows(level_for(&map, cwd), kind)
}

pub fn canon(cwd: &str) -> String {
    std::fs::canonicalize(cwd).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| cwd.to_owned())
}

pub fn terminal_allowed(core: &HostCore, terminal_id: &str, kind: &str) -> bool {
    let raw = core.prefs().and_then(|p| p.get(KEY_LEVELS));
    if raw.is_none() {
        return true;
    }
    let vm = core.vm();
    let cwd = vm.snapshot().state.terminals.values().find(|t| t.id == terminal_id).and_then(|t| t.cwd.as_deref().map(canon));
    let permission = match vm.inbox().iter().find(|i| i.terminal_id.as_deref() == Some(terminal_id)) {
        Some(item) => item.reason == InboxReason::Permission,
        None => true,
    };
    decide(raw.as_deref(), cwd.as_deref(), kind, permission)
}

pub fn push_kind(kind: &str) -> &str {
    if kind == "attention" {
        "waiting"
    } else {
        kind
    }
}

pub fn toast_allowed(core: &HostCore, toast: &Toast) -> bool {
    if let Some(turn) = &toast.idle {
        return terminal_allowed(core, &turn.terminal_id, "done");
    }
    let id = core.vm().snapshot().state.terminals.values().find(|t| tag_of(&format!("waiting:{}", t.id)) == toast.tag).map(|t| t.id.clone());
    match id {
        Some(id) => terminal_allowed(core, &id, "waiting"),
        None => true,
    }
}

#[cfg(test)]
mod tests;
