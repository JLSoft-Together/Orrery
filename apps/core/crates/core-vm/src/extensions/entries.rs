use serde::{Deserialize, Serialize};

use super::catalog::{CLAIMED_PLUGINS, CLAIMED_SERVERS};
use crate::collate::locale_compare;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExtField {
    #[serde(default)]
    pub secret: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExtInstall {
    #[serde(rename = "type", default)]
    pub kind: String,
    pub marketplace: Option<String>,
    pub plugins: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CatalogEntry {
    pub id: String,
    pub kind: String,
    pub server: Option<String>,
    #[serde(rename = "match")]
    pub matches: Option<Vec<String>>,
    pub fields: Vec<ExtField>,
    pub install: ExtInstall,
    pub scopes: Option<Vec<String>>,
    pub config_only: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct McpServerRow {
    pub name: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connector: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PluginRow {
    pub id: String,
    pub scope: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConfiguredRow {
    pub name: String,
    #[serde(default)]
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ExtStatus {
    pub plugins: Vec<PluginRow>,
    pub configured: Vec<ConfiguredRow>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryState {
    pub state: String,
    pub scopes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via_plugin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Others {
    pub servers: Vec<McpServerRow>,
    pub plugins: Vec<PluginRow>,
}

pub fn names_of(entry: &CatalogEntry) -> Vec<String> {
    entry.server.iter().cloned().chain(entry.matches.iter().flatten().cloned()).collect()
}

fn unique(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in items {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

pub fn plugin_ids(entry: &CatalogEntry) -> Vec<String> {
    if entry.install.kind != "plugins" {
        return Vec::new();
    }
    let market = entry.install.marketplace.as_deref().unwrap_or("undefined");
    entry.install.plugins.iter().flatten().map(|p| format!("{p}@{market}")).collect()
}

pub fn entry_state(entry: &CatalogEntry, status: Option<&ExtStatus>, mcp: Option<&[McpServerRow]>) -> EntryState {
    let none = ExtStatus::default();
    let status = status.unwrap_or(&none);
    if entry.kind == "plugin" {
        let ids = plugin_ids(entry);
        let rows: Vec<&PluginRow> = status.plugins.iter().filter(|p| ids.contains(&p.id)).collect();
        return EntryState {
            state: if rows.is_empty() { "notInstalled" } else { "installed" }.into(),
            scopes: unique(rows.iter().map(|r| r.scope.clone())),
            installed: Some(unique(rows.iter().map(|r| r.id.clone()))),
            total: Some(ids.len()),
            ..Default::default()
        };
    }
    let names: Vec<String> = names_of(entry).iter().map(|n| n.to_lowercase()).collect();
    let configured: Vec<&ConfiguredRow> = status.configured.iter().filter(|c| names.contains(&c.name.to_lowercase())).collect();
    let own = configured.first().copied();
    let live: Vec<&McpServerRow> = mcp.unwrap_or(&[]).iter().filter(|r| names.contains(&r.name.to_lowercase())).collect();
    let has_plugin = |r: &&McpServerRow| r.plugin.as_deref().is_some_and(|p| !p.is_empty());
    let row = own
        .and_then(|o| live.iter().find(|r| r.name.to_lowercase() == o.name.to_lowercase()).copied())
        .or_else(|| live.iter().find(|r| !has_plugin(r)).copied())
        .or_else(|| live.first().copied());
    let scopes = unique(configured.iter().flat_map(|c| c.scopes.iter().cloned()));
    if own.is_none() && row.is_none() {
        let state = if entry.install.kind == "guide" { "guide" } else { "notInstalled" };
        return EntryState { state: state.into(), scopes, ..Default::default() };
    }
    if entry.config_only == Some(true) {
        return match own {
            Some(o) => EntryState { state: "installed".into(), scopes, server: Some(o.name.clone()), ..Default::default() },
            None => EntryState { state: "notInstalled".into(), scopes, ..Default::default() },
        };
    }
    let via = if own.is_none() { row.and_then(|r| r.plugin.clone()).filter(|p| !p.is_empty()) } else { None };
    EntryState {
        state: row.map_or_else(|| "unknown".to_string(), |r| r.state.clone()),
        scopes,
        server: own.map(|o| o.name.clone()).or_else(|| row.map(|r| r.name.clone())),
        via_plugin: via,
        ..Default::default()
    }
}

pub fn others(status: Option<&ExtStatus>, mcp: Option<&[McpServerRow]>) -> Others {
    let none = ExtStatus::default();
    let status = status.unwrap_or(&none);
    let mut by_name: Vec<McpServerRow> = Vec::new();
    let claimed = |name: &str| CLAIMED_SERVERS.contains(&name.to_lowercase().as_str());
    fn put(list: &mut Vec<McpServerRow>, row: McpServerRow) {
        match list.iter_mut().find(|r| r.name == row.name) {
            Some(slot) => *slot = row,
            None => list.push(row),
        }
    }
    for c in status.configured.iter().filter(|c| !claimed(&c.name)) {
        put(&mut by_name, McpServerRow { name: c.name.clone(), state: "unknown".into(), scopes: c.scopes.clone(), ..Default::default() });
    }
    for r in mcp.unwrap_or(&[]).iter().filter(|r| !claimed(&r.name)) {
        let mut row = r.clone();
        if row.scopes.is_empty() {
            row.scopes = by_name.iter().find(|x| x.name == r.name).map(|x| x.scopes.clone()).unwrap_or_default();
        }
        put(&mut by_name, row);
    }
    by_name.sort_by(|a, b| locale_compare(&a.name, &b.name));
    let mut plugins: Vec<PluginRow> = status.plugins.iter().filter(|p| !CLAIMED_PLUGINS.contains(&p.id.as_str())).cloned().collect();
    plugins.sort_by(|a, b| locale_compare(&a.id, &b.id));
    Others { servers: by_name, plugins }
}

pub fn default_scope(entry: &CatalogEntry, project: bool) -> String {
    if let Some(only) = entry.scopes.as_ref().and_then(|s| s.first()) {
        return only.clone();
    }
    if !project {
        return "user".into();
    }
    if entry.fields.iter().any(|f| f.secret) { "local" } else { "project" }.into()
}

pub fn remove_scope(scopes: &[String], project: bool) -> Option<&'static str> {
    let has = |s: &str| scopes.iter().any(|x| x == s);
    if !project {
        return has("user").then_some("user");
    }
    if has("local") {
        Some("local")
    } else if has("project") {
        Some("project")
    } else {
        None
    }
}
