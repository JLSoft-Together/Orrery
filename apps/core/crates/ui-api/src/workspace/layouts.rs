use super::link::WorkspaceLink;
use crate::error::UiError;
use crate::hostmap::typed;
use crate::preview::{LayoutsFailure, LayoutsSaveOk, LayoutsSaveResult};
use core_vm::workspace::layouts::{LayoutDraft, SavedLayout};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum SaveOutcome {
    Saved(SavedLayout),
    Rejected(String),
}

pub fn parse_list(raw: Value) -> Vec<SavedLayout> {
    let Value::Array(items) = raw else { return Vec::new() };
    items.into_iter().filter_map(|v| serde_json::from_value::<SavedLayout>(v).ok()).collect()
}

pub fn list(link: &dyn WorkspaceLink, project: &str) -> Result<Vec<SavedLayout>, UiError> {
    Ok(parse_list(link.call("ccm:layouts-list", vec![Value::from(project)])?))
}

pub fn save(link: &dyn WorkspaceLink, draft: &LayoutDraft) -> Result<SaveOutcome, UiError> {
    let body = serde_json::to_value(draft).map_err(|_| UiError::invalid("layout"))?;
    let out: LayoutsSaveResult = typed(link.call("ccm:layouts-save", vec![body])?, "ccm:layouts-save")?;
    Ok(match out {
        LayoutsSaveResult::Failed(LayoutsFailure { error, .. }) => SaveOutcome::Rejected(error),
        LayoutsSaveResult::Done(LayoutsSaveOk { layout, .. }) => match serde_json::from_value::<SavedLayout>(layout) {
            Ok(l) => SaveOutcome::Saved(l),
            Err(_) => return Err(UiError::failed("ccm:layouts-save")),
        },
    })
}

pub fn delete(link: &dyn WorkspaceLink, project: &str, id: &str) -> Result<bool, UiError> {
    typed(link.call("ccm:layouts-delete", vec![Value::from(project), Value::from(id)])?, "ccm:layouts-delete")
}

pub fn set_open_on_start(link: &dyn WorkspaceLink, project: &str, id: Option<&str>) -> Result<bool, UiError> {
    let id = id.map_or(Value::Null, Value::from);
    typed(link.call("ccm:layouts-start", vec![Value::from(project), id])?, "ccm:layouts-start")
}
