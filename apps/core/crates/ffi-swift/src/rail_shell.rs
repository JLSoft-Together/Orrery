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
    core_vm::text::mask_text(&text)
}

#[uniffi::export]
pub fn accounts_chip_menus_json(list_reply_json: String, now_ms: f64) -> Result<String, OrreryError> {
    let reply: serde_json::Value = serde_json::from_str(&list_reply_json).map_err(|e| OrreryError::Api { code: "invalid".to_owned(), detail: Some(format!("accounts reply: {e}")) })?;
    let none = |_: &str| BTreeMap::new();
    let menus = core_vm::accounts::chip::chip_menus(&reply, &none, now_ms);
    serde_json::to_string(&menus).map_err(|e| OrreryError::Api { code: "failed".to_owned(), detail: Some(e.to_string()) })
}
