use super::link::WorkspaceLink;
use crate::cmdhist::CmdHistEntry;
use crate::error::UiError;
use crate::hostmap::typed;
use serde_json::{json, Value};

pub fn list(link: &dyn WorkspaceLink, project: &str) -> Result<Vec<CmdHistEntry>, UiError> {
    typed(link.call("ccm:cmdhist-list", vec![Value::from(project)])?, "ccm:cmdhist-list")
}

pub fn add(link: &dyn WorkspaceLink, project: &str, entry: &CmdHistEntry) -> Result<bool, UiError> {
    let body = json!({"cmd": entry.cmd, "code": entry.code, "ms": entry.ms, "at": entry.at});
    typed(link.call("ccm:cmdhist-add", vec![Value::from(project), body])?, "ccm:cmdhist-add")
}

pub fn remove(link: &dyn WorkspaceLink, project: &str, cmd: &str, at: u64) -> Result<bool, UiError> {
    let body = json!({"cmd": cmd, "at": at});
    typed(link.call("ccm:cmdhist-remove", vec![Value::from(project), body])?, "ccm:cmdhist-remove")
}
