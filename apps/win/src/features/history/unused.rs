use core_vm::history::tool_stats::{UnusedItem, unused_items};
use serde_json::Value;

pub const UNUSED_MAX: usize = 12;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Inventory {
    #[default]
    Loading,
    Failed,
    Ready(Value),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Unused {
    Loading,
    Failed,
    NoInventory,
    NoStats,
    Items(Vec<UnusedItem>),
}

pub fn unused(inventory: &Inventory, stats: Option<&Value>, stats_failed: bool) -> Unused {
    let status = match inventory {
        Inventory::Loading => return Unused::Loading,
        Inventory::Failed => return Unused::Failed,
        Inventory::Ready(v) => v,
    };
    if !status.get("configured").is_some_and(Value::is_array) && !status.get("skills").is_some_and(Value::is_object) {
        return Unused::NoInventory;
    }
    let Some(stats) = stats else { return if stats_failed { Unused::NoStats } else { Unused::Loading } };
    if !stats.get("used30").is_some_and(Value::is_object) {
        return Unused::NoStats;
    }
    let Ok(inventory) = serde_json::from_value(status.clone()) else { return Unused::NoInventory };
    let Ok(stats) = serde_json::from_value(stats.clone()) else { return Unused::NoStats };
    let mut items = unused_items(Some(&inventory), Some(&stats));
    items.dedup();
    Unused::Items(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stats() -> Value {
        json!({"days": 30, "project": null, "projects": [], "tools": [], "skills": [], "agents": [], "mcp": [], "used30": {"skills": ["alpha"], "mcp": []}})
    }

    #[test]
    fn needs_both_real_inputs_and_never_guesses() {
        let status = Inventory::Ready(json!({"configured": [{"name": "idle", "scopes": ["user"]}], "skills": {"user": ["alpha", "beta"], "project": []}}));
        assert_eq!(unused(&Inventory::Loading, Some(&stats()), false), Unused::Loading);
        assert_eq!(unused(&Inventory::Failed, Some(&stats()), false), Unused::Failed);
        assert_eq!(unused(&Inventory::Ready(Value::Null), Some(&stats()), false), Unused::NoInventory);
        assert_eq!(unused(&status, None, false), Unused::Loading);
        assert_eq!(unused(&status, None, true), Unused::NoStats);
        assert_eq!(unused(&status, Some(&json!({})), false), Unused::NoStats);
        let Unused::Items(items) = unused(&status, Some(&stats()), false) else { panic!("items") };
        assert_eq!(items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["idle", "beta"]);
    }
}
