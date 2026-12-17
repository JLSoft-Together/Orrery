use crate::features::workspace::layout::{Layout, Tab, TabKind, ToolTab};
use gpui::Global;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

pub trait HostContext: Send + Sync {
    fn set_rail(&self, json: &str) -> bool;
    fn set_inbox(&self, json: &str) -> bool;
    fn set_usage(&self, json: &str) -> bool;
}

#[derive(Clone)]
pub struct HostContexts(pub Arc<dyn HostContext>);

impl Global for HostContexts {}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TermInfo {
    pub preset: String,
    pub cwd: Option<String>,
    pub title: String,
    pub terminal_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneSpec {
    pub key: String,
    pub kind: &'static str,
    pub preset: String,
    pub terminal_id: Option<String>,
    pub path: Option<String>,
    pub cwd: Option<String>,
    pub label: Option<String>,
}

pub fn pane_key(tab: &Tab) -> String {
    format!("t{}", tab.id.0)
}

pub fn pane_spec(tab: &Tab, term_of: &dyn Fn(&str) -> Option<TermInfo>) -> PaneSpec {
    let key = pane_key(tab);
    match &tab.kind {
        TabKind::Session(id) => {
            let info = term_of(id);
            PaneSpec {
                key,
                kind: "term",
                preset: info.as_ref().map_or_else(|| "claude".to_owned(), |i| i.preset.clone()),
                terminal_id: Some(id.clone()),
                path: None,
                cwd: info.as_ref().and_then(|i| i.cwd.clone()),
                label: info.map(|i| i.title).filter(|t| !t.is_empty()),
            }
        }
        TabKind::Local(l) => PaneSpec {
            key,
            kind: "term",
            preset: l.agent.program().unwrap_or("shell").to_owned(),
            terminal_id: None,
            path: None,
            cwd: l.cwd.clone(),
            label: None,
        },
        TabKind::Tool(ToolTab::Changes { repo }) => PaneSpec { key, kind: "changes", preset: "changes".into(), terminal_id: None, path: Some(repo.clone()), cwd: Some(repo.clone()), label: None },
        TabKind::Tool(ToolTab::Files { root }) => PaneSpec { key, kind: "file", preset: "file".into(), terminal_id: None, path: Some(root.clone()), cwd: Some(root.clone()), label: None },
        TabKind::Tool(ToolTab::Log { repo }) => PaneSpec { key, kind: "log", preset: "log".into(), terminal_id: None, path: Some(repo.clone()), cwd: Some(repo.clone()), label: None },
    }
}

pub fn pane_specs(layout: &Layout, term_of: &dyn Fn(&str) -> Option<TermInfo>) -> Vec<PaneSpec> {
    layout.groups.iter().flat_map(|g| g.tabs.iter()).map(|t| pane_spec(t, term_of)).collect()
}

pub fn active_key(layout: &Layout) -> Option<String> {
    layout.active_tab().map(pane_key)
}

fn pane_json(p: &PaneSpec) -> Value {
    let mut v = json!({"key": p.key, "kind": p.kind, "preset": p.preset, "state": "running"});
    let o = v.as_object_mut();
    if let Some(o) = o {
        for (k, val) in [("terminalId", &p.terminal_id), ("path", &p.path), ("cwd", &p.cwd)] {
            if let Some(val) = val {
                o.insert(k.to_owned(), json!(val));
            }
        }
    }
    v
}

pub fn rail_context(panes: &[PaneSpec], active: Option<&str>, probe_repos: bool) -> String {
    let tabs: Vec<Value> = panes.iter().map(|p| json!({"key": p.key, "root": {"pane": p.key}, "focus": p.key})).collect();
    let labels: BTreeMap<&str, &str> = panes.iter().filter_map(|p| p.label.as_deref().map(|l| (p.key.as_str(), l))).collect();
    json!({
        "tabs": tabs,
        "panes": panes.iter().map(pane_json).collect::<Vec<_>>(),
        "activeKey": active,
        "labels": labels,
        "probeRepos": probe_repos,
    })
    .to_string()
}

pub fn inbox_context(panes: &[PaneSpec]) -> String {
    let pane_of: BTreeMap<&str, &str> = panes.iter().filter_map(|p| p.terminal_id.as_deref().map(|t| (t, p.key.as_str()))).collect();
    json!({"paneOf": pane_of}).to_string()
}

pub fn usage_query(today: &str) -> String {
    json!({"range": "30d", "today": today}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::workspace::layout::LocalLaunch;

    fn info(id: &str) -> Option<TermInfo> {
        (id == "s1").then(|| TermInfo { preset: "codex".into(), cwd: Some("/r/app".into()), title: "Fix bug".into(), terminal_id: "s1".into() })
    }

    fn layout() -> Layout {
        let mut l = Layout::default();
        l.open_session("s1");
        l.open_session("gone");
        l.launch(LocalLaunch::shell_in(Some("/w".into())));
        l.open_tool(ToolTab::Changes { repo: "/r/app".into() });
        l
    }

    #[test]
    fn every_tab_becomes_a_core_pane_in_layout_order() {
        let specs = pane_specs(&layout(), &info);
        assert_eq!(specs.len(), 4);
        assert_eq!((specs[0].kind, specs[0].preset.as_str(), specs[0].terminal_id.as_deref()), ("term", "codex", Some("s1")));
        assert_eq!(specs[0].label.as_deref(), Some("Fix bug"));
        assert_eq!(specs[1].preset, "claude");
        assert_eq!(specs[1].label, None);
        assert_eq!((specs[2].preset.as_str(), specs[2].cwd.as_deref()), ("shell", Some("/w")));
        assert_eq!((specs[3].kind, specs[3].path.as_deref()), ("changes", Some("/r/app")));
    }

    #[test]
    fn rail_context_has_tabs_panes_active_and_labels() {
        let l = layout();
        let specs = pane_specs(&l, &info);
        let v: Value = serde_json::from_str(&rail_context(&specs, active_key(&l).as_deref(), true)).unwrap_or_default();
        assert_eq!(v["tabs"].as_array().map(Vec::len), Some(4));
        assert_eq!(v["tabs"][0]["root"]["pane"], specs[0].key.as_str());
        assert_eq!(v["panes"][0]["terminalId"], "s1");
        assert_eq!(v["panes"][0]["state"], "running");
        assert_eq!(v["panes"][2].get("terminalId"), None);
        assert_eq!(v["activeKey"], specs[3].key.as_str());
        assert_eq!(v["labels"][specs[0].key.as_str()], "Fix bug");
        assert_eq!(v["probeRepos"], true);
    }

    #[test]
    fn inbox_context_maps_terminals_to_panes_and_usage_asks_30_days() {
        let specs = pane_specs(&layout(), &info);
        let v: Value = serde_json::from_str(&inbox_context(&specs)).unwrap_or_default();
        assert_eq!(v["paneOf"]["s1"], specs[0].key.as_str());
        assert_eq!(v["paneOf"]["gone"], specs[1].key.as_str());
        assert_eq!(v["paneOf"].as_object().map(|o| o.len()), Some(2));
        let q: Value = serde_json::from_str(&usage_query("2026-12-16")).unwrap_or_default();
        assert_eq!((q["range"].as_str(), q["today"].as_str()), (Some("30d"), Some("2026-12-16")));
        assert!(rail_context(&[], None, false).contains("\"activeKey\":null"));
    }
}
