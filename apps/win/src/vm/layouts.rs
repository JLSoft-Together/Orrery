use serde::{Deserialize, Serialize};

pub const LAYOUTS_MAX: usize = 20;
pub const NAME_MAX: usize = 60;
pub const GROUPS_MAX: usize = 4;
pub const TABS_MAX: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SavedTab {
    Session { id: String },
    Shell { cwd: Option<String> },
    Changes { repo: String },
    Files { root: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedGroup {
    pub tabs: Vec<SavedTab>,
    pub active: usize,
    pub weight: f32,
}

impl Default for SavedGroup {
    fn default() -> Self {
        SavedGroup { tabs: Vec::new(), active: 0, weight: 1.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLayout {
    pub name: String,
    pub groups: Vec<SavedGroup>,
    pub focused: usize,
}

impl SavedLayout {
    pub fn tab_count(&self) -> usize {
        self.groups.iter().map(|g| g.tabs.len()).sum()
    }

    pub fn sanitized(mut self) -> SavedLayout {
        self.groups.retain(|g| !g.tabs.is_empty());
        self.groups.truncate(GROUPS_MAX);
        for g in &mut self.groups {
            g.tabs.truncate(TABS_MAX);
            g.active = g.active.min(g.tabs.len().saturating_sub(1));
            if !g.weight.is_finite() || g.weight <= 0.0 {
                g.weight = 1.0;
            }
        }
        self.focused = self.focused.min(self.groups.len().saturating_sub(1));
        self
    }
}

pub fn clean_name(raw: &str) -> Option<String> {
    let s: String = raw.chars().filter(|c| !c.is_control()).collect();
    let s = s.trim();
    (!s.is_empty()).then(|| s.chars().take(NAME_MAX).collect())
}

pub fn upsert(list: &mut Vec<SavedLayout>, layout: SavedLayout) {
    list.retain(|l| l.name != layout.name);
    list.insert(0, layout);
    list.truncate(LAYOUTS_MAX);
}

pub fn sanitize_all(list: &mut Vec<SavedLayout>) {
    let mut seen = std::collections::HashSet::new();
    list.retain(|l| clean_name(&l.name).is_some() && seen.insert(l.name.clone()));
    for l in list.iter_mut() {
        *l = std::mem::take(l).sanitized();
    }
    list.retain(|l| l.tab_count() > 0);
    list.truncate(LAYOUTS_MAX);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(name: &str) -> SavedLayout {
        SavedLayout { name: name.into(), groups: vec![SavedGroup { tabs: vec![SavedTab::Shell { cwd: None }], active: 5, weight: f32::NAN }], focused: 3 }
    }

    #[test]
    fn upsert_replaces_by_name_and_caps() {
        let mut list = Vec::new();
        for i in 0..(LAYOUTS_MAX + 2) {
            upsert(&mut list, layout(&format!("l{i}")));
        }
        assert_eq!(list.len(), LAYOUTS_MAX);
        upsert(&mut list, layout("l5"));
        assert_eq!(list[0].name, "l5");
        assert_eq!(list.iter().filter(|l| l.name == "l5").count(), 1);
        sanitize_all(&mut list);
        assert_eq!((list[0].groups[0].active, list[0].groups[0].weight, list[0].focused), (0, 1.0, 0));
        assert_eq!(clean_name("  Review\u{7} "), Some("Review".into()));
        assert_eq!(clean_name(" "), None);
        let json = serde_json::to_string(&SavedTab::Session { id: "t".into() }).unwrap_or_default();
        assert_eq!(json, r#"{"kind":"session","id":"t"}"#);
    }
}
