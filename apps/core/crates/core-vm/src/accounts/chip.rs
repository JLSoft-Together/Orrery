use serde::Serialize;
use serde_json::{json, Value};

use super::expiry::{login_expiry, LoginExpiry};
use super::view::{can_auto, chip_label, limit_pct, normalize_group, selected_id, show_switcher, AccountGroup, ChipLabel, LimitsByHome, AUTO_PICK};

pub const PROVIDERS: [&str; 2] = ["claude", "codex"];
pub const LIST_CHANNEL: &str = "ccm:accounts-list";
pub const PICK_CHANNEL: &str = "ccm:accounts-pick";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipRow {
    pub id: String,
    pub email: Option<String>,
    pub logged_in: bool,
    pub checked: bool,
    pub relogin: bool,
    pub expiry: Option<LoginExpiry>,
    pub limit_pct: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipMenu {
    pub provider: String,
    pub visible: bool,
    pub label: ChipLabel,
    pub auto_row: Option<bool>,
    pub rows: Vec<ChipRow>,
}

pub fn chip_menu(provider: &str, g: &AccountGroup, limits: &LimitsByHome, now: f64) -> ChipMenu {
    let selected = selected_id(g);
    let rows = g
        .list
        .iter()
        .map(|a| ChipRow {
            id: a.id.clone(),
            email: a.email.clone(),
            logged_in: a.logged_in,
            checked: selected == a.id,
            relogin: !a.logged_in,
            expiry: if a.logged_in { login_expiry(a.login_expires_at, now) } else { None },
            limit_pct: limits.get(&a.home_key).map(limit_pct),
        })
        .collect();
    ChipMenu {
        provider: provider.to_string(),
        visible: show_switcher(g),
        label: chip_label(g, limits, now),
        auto_row: can_auto(g).then_some(selected == AUTO_PICK),
        rows,
    }
}

pub fn chip_menus(list_reply: &Value, limits: &dyn Fn(&str) -> LimitsByHome, now: f64) -> Vec<ChipMenu> {
    PROVIDERS
        .iter()
        .map(|p| chip_menu(p, &normalize_group(list_reply.get(*p).unwrap_or(&Value::Null)), &limits(p), now))
        .collect()
}

pub fn pick_request(menu: &ChipMenu, id: &str) -> Option<(&'static str, Vec<Value>)> {
    let known = (id == AUTO_PICK && menu.auto_row.is_some()) || menu.rows.iter().any(|r| r.id == id);
    let current = if id == AUTO_PICK { menu.auto_row == Some(true) } else { menu.rows.iter().any(|r| r.id == id && r.checked) };
    (known && !current).then(|| (PICK_CHANNEL, vec![json!(menu.provider), json!(id)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::view::AccountLimit;

    fn reply() -> Value {
        json!({
            "claude": { "pick": "b1", "token": "sk-secret", "list": [
                { "id": "system", "email": "a@x.io", "loggedIn": true, "homeKey": "system", "accessToken": "sk-1" },
                { "id": "b1", "email": "b@x.io", "loggedIn": true, "homeKey": "hb" },
                { "id": "c1", "email": "c@x.io", "loggedIn": false, "homeKey": "hc" }
            ]},
            "codex": { "pick": "system", "list": [{ "id": "system", "loggedIn": true, "homeKey": "system" }] }
        })
    }

    fn limits(p: &str) -> LimitsByHome {
        if p == "claude" {
            [("hb".to_string(), AccountLimit { used_pct: 41.6, resets_at: None })].into()
        } else {
            LimitsByHome::new()
        }
    }

    #[test]
    fn builds_one_menu_per_agent_without_secrets() {
        let menus = chip_menus(&reply(), &limits, 1_790_000_000_000.0);
        assert_eq!(menus.len(), 2);
        let c = &menus[0];
        assert!(c.visible);
        assert_eq!(c.auto_row, Some(false));
        assert_eq!(c.rows.iter().map(|r| (r.id.as_str(), r.checked, r.relogin)).collect::<Vec<_>>(), vec![("system", false, false), ("b1", true, false), ("c1", false, true)]);
        assert_eq!(c.rows[1].limit_pct, Some(42));
        assert!(!menus[1].visible);
        assert!(!serde_json::to_string(&menus).unwrap().contains("sk-"));
    }

    #[test]
    fn one_tap_pick_targets_the_typed_channel_and_skips_no_ops() {
        let menus = chip_menus(&reply(), &limits, 0.0);
        assert_eq!(pick_request(&menus[0], "system"), Some((PICK_CHANNEL, vec![json!("claude"), json!("system")])));
        assert_eq!(pick_request(&menus[0], AUTO_PICK), Some((PICK_CHANNEL, vec![json!("claude"), json!("auto")])));
        assert_eq!(pick_request(&menus[0], "b1"), None);
        assert_eq!(pick_request(&menus[0], "ghost"), None);
        assert_eq!(pick_request(&menus[1], AUTO_PICK), None);
    }
}
