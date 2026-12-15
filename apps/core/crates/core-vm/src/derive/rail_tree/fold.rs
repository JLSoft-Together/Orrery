use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const TREE_KEY: &str = "ccm.rail.tree";
pub const TREE_VERSION: u32 = 1;
pub const LEGACY_GROUP_KEY: &str = "ccm.next.railGroup";
pub const LEGACY_COLLAPSED_KEY: &str = "ccm.next.railCollapsed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FoldDefault {
    #[default]
    Live,
    Needs,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeFold {
    pub version: u32,
    pub default: FoldDefault,
    pub folded: Vec<String>,
    pub opened: Vec<String>,
    pub scroll_top: f64,
}

impl Default for TreeFold {
    fn default() -> TreeFold {
        TreeFold { version: TREE_VERSION, default: FoldDefault::Live, folded: Vec::new(), opened: Vec::new(), scroll_top: 0.0 }
    }
}

impl TreeFold {
    pub fn is_folded(&self, id: &str, default_folded: bool) -> bool {
        if self.folded.iter().any(|x| x == id) {
            return true;
        }
        if self.opened.iter().any(|x| x == id) {
            return false;
        }
        default_folded
    }

    pub fn set(&mut self, id: &str, folded: bool, default_folded: bool) {
        self.folded.retain(|x| x != id);
        self.opened.retain(|x| x != id);
        if folded && !default_folded {
            self.folded.push(id.to_string());
        } else if !folded && default_folded {
            self.opened.push(id.to_string());
        }
    }

    pub fn toggle(&mut self, id: &str, default_folded: bool) -> bool {
        let next = !self.is_folded(id, default_folded);
        self.set(id, next, default_folded);
        next
    }

    pub fn prune(&mut self, alive: &[String]) {
        self.folded.retain(|x| alive.contains(x));
        self.opened.retain(|x| alive.contains(x));
    }

    pub fn set_scroll(&mut self, top: f64) {
        self.scroll_top = if top.is_finite() && top > 0.0 { top.floor() } else { 0.0 };
    }
}

fn ids(v: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in v.and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_str) {
        if !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    }
    out
}

pub fn parse_tree_fold(raw: Option<&str>) -> Option<TreeFold> {
    let v: Value = serde_json::from_str(raw?).ok()?;
    if v.get("version").and_then(Value::as_u64) != Some(u64::from(TREE_VERSION)) {
        return None;
    }
    let default = if v.get("default").and_then(Value::as_str) == Some("needs") { FoldDefault::Needs } else { FoldDefault::Live };
    let scroll = v.get("scrollTop").and_then(Value::as_f64).filter(|s| s.is_finite() && *s > 0.0).map_or(0.0, f64::floor);
    Some(TreeFold { version: TREE_VERSION, default, folded: ids(v.get("folded")), opened: ids(v.get("opened")), scroll_top: scroll })
}

pub fn serialize_tree_fold(fold: &TreeFold) -> String {
    serde_json::to_string(fold).unwrap_or_default()
}

pub fn migrate_legacy(group: Option<&str>, collapsed_raw: Option<&str>) -> TreeFold {
    let default = if group == Some("status") { FoldDefault::Needs } else { FoldDefault::Live };
    let collapsed: Vec<String> = collapsed_raw
        .and_then(|r| serde_json::from_str::<Value>(r).ok())
        .map(|v| ids(Some(&v)))
        .unwrap_or_default();
    TreeFold { default, folded: collapsed.into_iter().map(|k| format!("p:{k}")).collect(), ..TreeFold::default() }
}

pub fn load_tree_fold(current: Option<&str>, legacy_group: Option<&str>, legacy_collapsed: Option<&str>) -> TreeFold {
    parse_tree_fold(current).unwrap_or_else(|| migrate_legacy(legacy_group, legacy_collapsed))
}
