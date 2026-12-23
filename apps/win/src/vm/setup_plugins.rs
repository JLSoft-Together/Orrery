use super::extensions::{ExtError, PluginView};
use serde_json::{Value, json};

pub const INSTALL: &str = "ccm:ext-install";
pub const REMOVE: &str = "ccm:ext-remove";
pub const LOGIN: &str = "ccm:ext-login";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogPlugin {
    pub id: &'static str,
    pub name: &'static str,
    pub plugins: &'static [&'static str],
}

pub const CATALOG: [CatalogPlugin; 4] = [
    CatalogPlugin {
        id: "pm-skills",
        name: "PM Skills",
        plugins: &["pm-product-discovery", "pm-product-strategy", "pm-execution", "pm-market-research", "pm-data-analytics", "pm-go-to-market", "pm-marketing-growth", "pm-toolkit", "pm-ai-shipping"],
    },
    CatalogPlugin { id: "ui-ux-pro-max", name: "UI/UX Pro Max", plugins: &["ui-ux-pro-max"] },
    CatalogPlugin { id: "frontend-design", name: "Frontend Design", plugins: &["frontend-design"] },
    CatalogPlugin { id: "unity-plugin", name: "Unity Agent", plugins: &["unity"] },
];

fn base(id: &str) -> &str {
    id.split_once('@').map_or(id, |(b, _)| b)
}

pub fn installed(entry: &CatalogPlugin, have: &[PluginView]) -> bool {
    entry.plugins.iter().all(|p| have.iter().any(|h| base(&h.id) == *p))
}

pub fn install_args(entry: &CatalogPlugin) -> Vec<Value> {
    vec![json!({ "id": entry.id, "values": {}, "scope": "user" })]
}

pub fn remove_args(plugin: &PluginView, dir: Option<&str>) -> Vec<Value> {
    let mut req = json!({ "kind": "plugin", "name": plugin.id, "scope": plugin.scope });
    if let Some(d) = dir.filter(|_| plugin.scope != "user") {
        req["dir"] = json!(d);
    }
    vec![req]
}

pub fn login_ok(name: &str) -> bool {
    let mut cs = name.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_alphanumeric()) && name.len() <= 100 && cs.all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
}

pub fn login_args(name: &str, dir: Option<&str>) -> Option<Vec<Value>> {
    login_ok(name).then(|| vec![json!(name), json!(dir)])
}

pub fn needs_login(state: &str) -> bool {
    matches!(state, "needs-auth" | "needsAuth")
}

pub fn outcome(v: &Value) -> Result<(), ExtError> {
    match v.get("ok") {
        Some(Value::Bool(false)) => Err(ExtError(v.get("code").or_else(|| v.get("error")).and_then(Value::as_str).unwrap_or("failed").to_owned())),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pv(id: &str, scope: &str) -> PluginView {
        PluginView { id: id.into(), scope: scope.into(), enabled: true }
    }

    #[test]
    fn catalog_matches_the_core_plugin_entries() {
        let raw: Vec<Value> = serde_json::from_str(include_str!("../../../core/crates/core-desk/src/extensions/catalog.json")).expect("catalog");
        let core: Vec<(String, Vec<String>)> = raw
            .iter()
            .filter(|e| e["install"]["type"] == "plugins")
            .map(|e| (e["id"].as_str().unwrap_or("").to_owned(), e["install"]["plugins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()))
            .collect();
        let ours: Vec<(String, Vec<String>)> = CATALOG.iter().map(|c| (c.id.to_owned(), c.plugins.iter().map(|p| (*p).to_owned()).collect())).collect();
        assert_eq!(ours, core);
    }

    #[test]
    fn installed_needs_every_plugin_of_the_entry() {
        let pm = &CATALOG[0];
        let ui = &CATALOG[1];
        let have = vec![pv("ui-ux-pro-max@ui-ux-pro-max-skill", "user"), pv("pm-toolkit@pm-skills", "user")];
        assert!(installed(ui, &have));
        assert!(!installed(pm, &have));
        assert_eq!(install_args(ui), vec![json!({ "id": "ui-ux-pro-max", "values": {}, "scope": "user" })]);
        assert_eq!(remove_args(&have[0], Some("/w")), vec![json!({ "kind": "plugin", "name": "ui-ux-pro-max@ui-ux-pro-max-skill", "scope": "user" })]);
        assert_eq!(remove_args(&pv("x@y", "project"), Some("/w")), vec![json!({ "kind": "plugin", "name": "x@y", "scope": "project", "dir": "/w" })]);
    }

    #[test]
    fn login_names_are_checked_like_core() {
        assert_eq!(login_args("github", Some("/w")), Some(vec![json!("github"), json!("/w")]));
        assert_eq!(login_args("plugin:linear:server", None), Some(vec![json!("plugin:linear:server"), Value::Null]));
        assert_eq!(login_args("-x", None), None);
        assert_eq!(login_args("a b", None), None);
        assert_eq!(login_args(&"a".repeat(101), None), None);
        assert!(needs_login("needs-auth"));
        assert!(!needs_login("connected"));
        assert_eq!(outcome(&json!({ "ok": false, "code": "busy" })), Err(ExtError("busy".into())));
        assert_eq!(outcome(&json!({ "ok": false, "error": "busy" })), Err(ExtError("busy".into())));
        assert!(outcome(&json!({ "ok": false, "code": "cancelled" })).is_err_and(|e| e.silent()));
        assert_eq!(outcome(&json!({ "ok": true })), Ok(()));
    }
}
