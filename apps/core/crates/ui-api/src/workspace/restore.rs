use super::link::WorkspaceLink;
use crate::error::UiError;
use crate::hostmap::typed;
use crate::restore::RunState;
use core_vm::workspace::restore::{flag_text, gone_dirs, read_flag, unique_dirs, RestoreMode, RunInfo, LOGIN_HINT_KEY, RESTORE_MODE_KEY};
use serde_json::Value;
use std::collections::BTreeSet;

pub fn run_state(link: &dyn WorkspaceLink) -> Result<RunInfo, UiError> {
    let s: RunState = typed(link.call("ccm:run-state", Vec::new())?, "ccm:run-state")?;
    Ok(RunInfo { first: s.first, unclean: s.unclean })
}

pub fn dirs_exist(link: &dyn WorkspaceLink, dirs: &[String]) -> Result<Option<Vec<Option<bool>>>, UiError> {
    let list = unique_dirs(dirs);
    if list.is_empty() {
        return Ok(None);
    }
    let raw = link.call("ccm:dirs-exist", vec![Value::from(list)])?;
    let answer: Option<Vec<bool>> = typed(raw, "ccm:dirs-exist")?;
    Ok(answer.map(|v| v.into_iter().map(Some).collect()))
}

pub fn gone(link: &dyn WorkspaceLink, dirs: &[String]) -> Result<BTreeSet<String>, UiError> {
    let exists = dirs_exist(link, dirs)?;
    Ok(gone_dirs(dirs, exists.as_deref()))
}

pub fn mode(link: &dyn WorkspaceLink) -> RestoreMode {
    RestoreMode::read(link.pref(RESTORE_MODE_KEY).as_deref())
}

pub fn set_mode(link: &dyn WorkspaceLink, mode: RestoreMode) -> bool {
    link.set_pref(RESTORE_MODE_KEY, mode.as_str())
}

pub fn login_hint_off(link: &dyn WorkspaceLink) -> bool {
    read_flag(link.pref(LOGIN_HINT_KEY).as_deref())
}

pub fn set_login_hint_off(link: &dyn WorkspaceLink, on: bool) -> bool {
    link.set_pref(LOGIN_HINT_KEY, flag_text(on))
}
