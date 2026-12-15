use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::derive::menus::{action, sep, MenuEntry};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RailSelection {
    pub keys: Vec<String>,
    pub anchor: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct SelectMods {
    pub toggle: bool,
    pub range: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelRow {
    pub pane_key: String,
    pub tab_key: String,
    pub tab_row: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SelectionFacts {
    pub group: bool,
    pub ungroup: bool,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct SelectionMenuCtx {
    pub count: f64,
    pub group: bool,
    pub ungroup: bool,
    pub compare: Option<bool>,
}

pub type TPlural<'a> = &'a dyn Fn(&str, Option<&Value>, Option<f64>) -> String;

fn span(order: &[String], a: &str, b: &str) -> Vec<String> {
    let (i, j) = (order.iter().position(|k| k == a), order.iter().position(|k| k == b));
    match (i, j) {
        (Some(i), Some(j)) => order[i.min(j)..=i.max(j)].to_vec(),
        _ => {
            if order.iter().any(|k| k == b) {
                vec![b.to_string()]
            } else {
                Vec::new()
            }
        }
    }
}

fn union(a: &[String], b: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in a.iter().chain(b) {
        if !out.contains(k) {
            out.push(k.clone());
        }
    }
    out
}

pub fn click_select(sel: &RailSelection, key: &str, order: &[String], mods: SelectMods, current: Option<&str>) -> RailSelection {
    if !mods.toggle && !mods.range {
        return RailSelection::default();
    }
    let in_order = |c: &str| order.iter().any(|k| k == c);
    let seed: Vec<String> = if !sel.keys.is_empty() {
        sel.keys.clone()
    } else {
        match current {
            Some(c) if !c.is_empty() && c != key && in_order(c) => vec![c.to_string()],
            _ => Vec::new(),
        }
    };
    if mods.range {
        let anchor = sel.anchor.clone().unwrap_or_else(|| match current {
            Some(c) if !c.is_empty() && in_order(c) => c.to_string(),
            _ => key.to_string(),
        });
        let range = span(order, &anchor, key);
        return RailSelection { keys: if mods.toggle { union(&seed, &range) } else { range }, anchor: Some(anchor) };
    }
    let keys: Vec<String> = if seed.iter().any(|k| k == key) { seed.iter().filter(|k| *k != key).cloned().collect() } else { seed.into_iter().chain([key.to_string()]).collect() };
    if keys.is_empty() {
        RailSelection::default()
    } else {
        RailSelection { keys, anchor: Some(key.to_string()) }
    }
}

pub fn extend_select(sel: &RailSelection, from: &str, to: &str, order: &[String]) -> RailSelection {
    let anchor = sel.anchor.clone().unwrap_or_else(|| from.to_string());
    RailSelection { keys: span(order, &anchor, to), anchor: Some(anchor) }
}

pub fn prune_selection(sel: &RailSelection, exists: &dyn Fn(&str) -> bool) -> RailSelection {
    let keys: Vec<String> = sel.keys.iter().filter(|k| exists(k)).cloned().collect();
    if keys.len() == sel.keys.len() {
        return sel.clone();
    }
    if keys.is_empty() {
        return RailSelection::default();
    }
    let anchor = sel.anchor.clone().filter(|a| exists(a)).or_else(|| keys.first().cloned());
    RailSelection { keys, anchor }
}

pub fn selection_panes(keys: &[String], row_of: &dyn Fn(&str) -> Option<SelRow>, leaves_of: &dyn Fn(&str) -> Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for key in keys {
        let Some(row) = row_of(key) else { continue };
        let panes = if row.tab_row { leaves_of(&row.tab_key) } else { vec![row.pane_key.clone()] };
        for k in panes {
            if !out.contains(&k) {
                out.push(k);
            }
        }
    }
    out
}

pub fn selection_facts(panes: &[String], tab_of: &dyn Fn(&str) -> Option<(String, f64)>) -> SelectionFacts {
    let mut tabs: Vec<String> = Vec::new();
    let mut ungroup = false;
    for k in panes {
        let Some((key, size)) = tab_of(k) else { continue };
        if !tabs.contains(&key) {
            tabs.push(key);
        }
        if size > 1.0 {
            ungroup = true;
        }
    }
    SelectionFacts { group: panes.len() > 1 && tabs.len() > 1, ungroup }
}

pub fn selection_menu(ctx: &SelectionMenuCtx, t: TPlural<'_>) -> Vec<MenuEntry> {
    let off = |id: &str, label: String, on: bool| {
        let mut a = action(id, label, None);
        a.disabled = Some(on);
        MenuEntry::Action(a)
    };
    let mut out = vec![off("sel-group", t("railSelect.group", None, None), !ctx.group), off("sel-ungroup", t("railSelect.ungroup", None, None), !ctx.ungroup)];
    if let Some(compare) = ctx.compare {
        out.push(off("sel-compare", t("compareF7.menu", None, None), !compare));
    }
    out.push(sep());
    out.push(MenuEntry::Action(action("sel-close", t("railSelect.close", Some(&serde_json::json!({ "n": crate::remote::num_value(ctx.count) })), Some(ctx.count)), None)));
    out.push(sep());
    let mut clear = action("sel-clear", t("railSelect.clear", None, None), None);
    clear.shortcut = Some("Esc".into());
    out.push(MenuEntry::Action(clear));
    out
}
