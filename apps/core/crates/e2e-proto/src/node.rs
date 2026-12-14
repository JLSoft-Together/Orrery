use serde::{Deserialize, Serialize};

pub const ROLES: [&str; 20] = [
    "window", "dialog", "button", "textfield", "checkbox", "switch", "tab", "list", "row", "tree", "treeitem", "menu",
    "menuitem", "text", "image", "terminal", "editor", "chart", "webview", "scroll",
];

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodeInfo {
    pub id: String,
    pub role: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
    pub bounds: Bounds,
    pub enabled: bool,
    pub focused: bool,
    pub visible: bool,
    #[serde(default)]
    pub children: Vec<NodeInfo>,
}

impl NodeInfo {
    pub fn is_known_role(&self) -> bool {
        ROLES.contains(&self.role.as_str())
    }
}
