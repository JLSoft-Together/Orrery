mod slots;

use serde::Serialize;

use crate::shortcuts::bindings::{reserved_reason, Bindings, ReservedReason};
use crate::shortcuts::defaults::{default_workspace_rows, GLOBAL_DEFAULTS};
use crate::shortcuts::keys::{parse_chord, Chord};

pub use slots::{slot_of, title_key, MenuId, MenuSlot, DISPLAY_ONLY, SLOTS};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuModel {
    pub disabled: Vec<String>,
    pub checked: Vec<(String, bool)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItemSpec {
    pub command_id: String,
    pub title_key: String,
    pub shortcut: Chord,
    pub enabled: bool,
    pub check: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum MenuEntry {
    Item(MenuItemSpec),
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuSection {
    pub id: &'static str,
    pub title_key: &'static str,
    pub entries: Vec<MenuEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MenuSpec {
    pub menus: Vec<MenuSection>,
}

impl MenuSpec {
    pub fn items(&self) -> impl Iterator<Item = &MenuItemSpec> {
        self.menus.iter().flat_map(|m| m.entries.iter()).filter_map(|e| match e {
            MenuEntry::Item(i) => Some(i),
            MenuEntry::Separator => None,
        })
    }

    pub fn item(&self, command_id: &str) -> Option<&MenuItemSpec> {
        self.items().find(|i| i.command_id == command_id)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"menus\":[]}".to_string())
    }
}

pub fn command_ids() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for id in default_workspace_rows(true).iter().chain(default_workspace_rows(false)).map(|r| r.0).chain(GLOBAL_DEFAULTS.iter().map(|r| r.0)) {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

pub fn menu_chord(bindings: &Bindings, command_id: &str, mac: bool) -> Option<Chord> {
    let keys = bindings.effective_keys(command_id, mac);
    let chord = parse_chord(&keys, mac)?;
    (!(mac && reserved_reason(&keys, mac) == Some(ReservedReason::Terminal))).then_some(chord)
}

pub fn build(bindings: &Bindings, mac: bool, model: &MenuModel) -> MenuSpec {
    let mut menus = Vec::new();
    for menu in MenuId::ALL {
        let mut entries: Vec<MenuEntry> = Vec::new();
        for slot in SLOTS.iter().filter(|s| s.menu == menu) {
            let Some(chord) = menu_chord(bindings, slot.command_id, mac) else { continue };
            if slot.separator_before && !entries.is_empty() {
                entries.push(MenuEntry::Separator);
            }
            entries.push(MenuEntry::Item(MenuItemSpec {
                command_id: slot.command_id.to_string(),
                title_key: title_key(slot.command_id),
                shortcut: chord,
                enabled: !model.disabled.iter().any(|d| d == slot.command_id),
                check: model.checked.iter().find(|(k, _)| k == slot.command_id).map(|(_, v)| *v),
            }));
        }
        if !entries.is_empty() {
            menus.push(MenuSection { id: menu.id(), title_key: menu.title_key(), entries });
        }
    }
    MenuSpec { menus }
}

pub fn build_json(overrides: Option<&str>, mac: bool) -> String {
    build(&Bindings::load(overrides), mac, &MenuModel::default()).to_json()
}

#[cfg(test)]
mod tests;
