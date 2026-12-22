use std::collections::BTreeMap;

use crate::handle::CoreHandle;
use crate::error::OrreryError;

#[uniffi::export]
impl CoreHandle {
    pub fn share_on(&self) -> bool {
        self.host().services().share_on()
    }

    pub fn share_set(&self, on: bool) -> bool {
        self.host().services().set_share(on)
    }

    pub fn share_toggle(&self) -> bool {
        self.host().services().toggle_share()
    }
}

#[uniffi::export]
pub fn share_mask_text(text: String) -> String {
    core_vm::text::mask_shared(&text)
}

#[uniffi::export]
pub fn accounts_chip_menus_json(list_reply_json: String, now_ms: f64) -> Result<String, OrreryError> {
    let reply: serde_json::Value = serde_json::from_str(&list_reply_json).map_err(|e| OrreryError::Api { code: "invalid".to_owned(), detail: Some(format!("accounts reply: {e}")) })?;
    let none = |_: &str| BTreeMap::new();
    let menus = core_vm::accounts::chip::chip_menus(&reply, &none, now_ms);
    serde_json::to_string(&menus).map_err(|e| OrreryError::Api { code: "failed".to_owned(), detail: Some(e.to_string()) })
}

fn invalid(what: &str, e: serde_json::Error) -> OrreryError {
    OrreryError::Api { code: "invalid".to_owned(), detail: Some(format!("{what}: {e}")) }
}

fn failed(e: serde_json::Error) -> OrreryError {
    OrreryError::Api { code: "failed".to_owned(), detail: Some(e.to_string()) }
}

#[uniffi::export]
pub fn phone_chip_json(status_json: String, blocks_json: String, now_ms: f64) -> Result<String, OrreryError> {
    use core_vm::derive::phone_chip::{phone_chip, push_muted, GuardBlock, PhoneStatus};
    let status: Option<PhoneStatus> = serde_json::from_str(&status_json).map_err(|e| invalid("remote status", e))?;
    let blocks: Vec<GuardBlock> = serde_json::from_str(&blocks_json).map_err(|e| invalid("guard blocks", e))?;
    let chip = phone_chip(status.as_ref(), &blocks, now_ms);
    let mut out = serde_json::to_value(chip).map_err(failed)?;
    out["pushMuted"] = serde_json::Value::Bool(push_muted(&chip));
    serde_json::to_string(&out).map_err(failed)
}

#[uniffi::export]
pub fn cli_rows_json(versions_json: String) -> Result<String, OrreryError> {
    use core_vm::derive::cli_version::{cli_rows, CliVersions};
    let versions: Option<CliVersions> = serde_json::from_str(&versions_json).map_err(|e| invalid("cli versions", e))?;
    serde_json::to_string(&cli_rows(versions.as_ref())).map_err(failed)
}

#[uniffi::export]
pub fn cli_update_command(id: String) -> String {
    core_vm::derive::cli_version::update_command(&id)
}

#[uniffi::export]
pub fn cli_doctor_command(id: String) -> String {
    core_vm::derive::cli_version::doctor_command(&id)
}
