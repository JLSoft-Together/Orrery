use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiPane {
    pub key: String,
    pub preset: String,
    pub cwd: Option<String>,
    pub resume: Option<String>,
    pub session: Option<String>,
    pub name: Option<String>,
    pub started: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiLayout {
    pub panes: Vec<UiPane>,
    pub active: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WsPane {
    pub key: String,
    pub preset: String,
    pub cwd: Option<String>,
    pub resume: Option<String>,
    pub session: Option<String>,
    pub fork: bool,
    pub name: Option<String>,
    pub account: Option<String>,
    pub launch: Option<Value>,
    pub parked: bool,
    pub tab: String,
    pub tab_name: Option<String>,
}
