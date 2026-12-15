use serde::Deserialize;
use serde_json::json;

use crate::derive::menus::{action, sep, MenuEntry, Translate};
use crate::derive::pane_menu::canonical_menu;
use crate::derive::rail_menu::compact_entry;

const A: &str = "workspace.tabActions.";
const MOVE: &str = "move:";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MoveTarget {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TabMenuCtx {
    pub active: bool,
    pub panes: usize,
    pub targets: Vec<MoveTarget>,
    pub others: usize,
    pub compact: Option<String>,
    pub zoomed: Option<bool>,
    pub zoom_keys: Option<String>,
    pub dim: Option<bool>,
    pub parked: Option<usize>,
    pub telegram: Option<String>,
    pub telegram_open: Option<bool>,
}

fn item(id: &str, label: String) -> MenuEntry {
    MenuEntry::Action(action(id, label, None))
}

fn with_shortcut(id: &str, label: String, shortcut: Option<String>) -> MenuEntry {
    let mut a = action(id, label, None);
    a.shortcut = shortcut.filter(|s| !s.is_empty());
    MenuEntry::Action(a)
}

pub fn tab_menu(ctx: &TabMenuCtx, t: Translate<'_>) -> Vec<MenuEntry> {
    let tr = |k: &str| t(k, None);
    let mut e: Vec<MenuEntry> = Vec::new();
    if let Some(n) = ctx.parked.filter(|n| *n > 0) {
        e.push(item("wake", t("workspace.parked.wakeTab", Some(&json!({ "n": n })))));
        e.push(sep());
    }
    if !ctx.active {
        e.push(item("open", tr(&format!("{A}open"))));
    }
    e.push(with_shortcut("rename", tr(&format!("{A}rename")), Some("F2".into())));
    if ctx.panes > 1 {
        e.push(item("ungroup", tr(&format!("{A}ungroup"))));
    }
    let mut mv = action("move", tr(&format!("{A}moveTo")), None);
    if ctx.targets.is_empty() {
        mv.disabled = Some(true);
        mv.hint = Some(tr(&format!("{A}noTargets")));
    } else {
        mv.children = Some(ctx.targets.iter().map(|x| item(&format!("{MOVE}{}", x.key), x.name.clone())).collect());
    }
    e.push(MenuEntry::Action(mv));
    if ctx.panes > 1 {
        e.push(sep());
        if ctx.zoomed == Some(true) {
            e.push(with_shortcut("unzoom", tr("workspace.zoom.unzoom"), ctx.zoom_keys.clone()));
        } else {
            e.push(with_shortcut("zoom", tr("workspace.zoom.zoom"), ctx.zoom_keys.clone()));
        }
        if let Some(dim) = ctx.dim {
            e.push(item("dim", tr(if dim { "workspace.dim.toggleOn" } else { "workspace.dim.menu" })));
        }
    }
    let compact = compact_entry(ctx.compact.as_deref(), t);
    let has_compact = !compact.is_empty();
    if has_compact {
        e.push(sep());
        e.extend(compact);
    }
    let linked = ctx.telegram.as_deref().filter(|s| !s.is_empty());
    let open = ctx.telegram_open == Some(true);
    if linked.is_some() || open {
        if !has_compact {
            e.push(sep());
        }
        if let Some(state) = linked {
            e.push(item("telegram-link", tr(if state == "linked" { "telegram.connect.menuLinked" } else { "telegram.connect.menu" })));
        }
        if open {
            e.push(item("telegram-open", tr("telegram.connect.menuOpen")));
        }
    }
    e.push(sep());
    e.push(item("close", tr(&format!("{A}close"))));
    let mut others = action("close-others", tr(&format!("{A}closeOthers")), None);
    others.disabled = Some(ctx.others < 1);
    e.push(MenuEntry::Action(others));
    canonical_menu(e, t)
}

pub fn move_target_of(id: &str) -> Option<String> {
    id.strip_prefix(MOVE).filter(|r| !r.is_empty()).map(String::from)
}
