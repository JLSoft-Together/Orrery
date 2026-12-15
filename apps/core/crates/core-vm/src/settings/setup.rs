use serde::{Deserialize, Serialize};

pub const SETUP_ORDER: [&str; 6] = ["notify", "toast", "sound", "statusLine", "hooks", "folder"];
pub const SETUP_COUNTED: [&str; 4] = ["notify", "toast", "statusLine", "hooks"];
pub const SETUP_DONE_KEY: &str = "ccm.setupDone";
pub const SETUP_HIDDEN_KEY: &str = "ccm.setupChip.hidden";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupItemState {
    pub id: String,
    pub available: bool,
    pub on: bool,
}

pub fn pending_setup(items: &[SetupItemState]) -> Vec<String> {
    items.iter().filter(|i| i.available && !i.on && SETUP_COUNTED.contains(&i.id.as_str())).map(|i| i.id.clone()).collect()
}

pub fn chip_hidden(hidden_flag: Option<&str>, done_flag: Option<&str>) -> bool {
    hidden_flag == Some("1") || done_flag == Some("1")
}

pub fn chip_visible(pending: &[String], hidden: bool) -> bool {
    !pending.is_empty() && !hidden
}
