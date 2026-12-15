use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::derive::menus::{action, sep, MenuEntry, Translate};
use crate::derive::pane_menu::canonical_menu;
use crate::shortcuts::{detach_keys, key_combo, Bindings};

pub const PANE_LAYOUT_PREFIX: &str = "layout:";
const LAYOUT_IDS: [&str; 7] = ["splitRight", "splitDown", "focus", "swap", "zoom", "detach", "close"];

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct JobCtx {
    pub set: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PaneContextCtx {
    pub multi: bool,
    pub zoomed: bool,
    pub zoom_keys: String,
    pub split: bool,
    pub job: Option<JobCtx>,
    pub compare: bool,
}

pub fn pane_context_menu(ctx: &PaneContextCtx, t: Translate<'_>) -> Vec<MenuEntry> {
    let mut e: Vec<MenuEntry> = Vec::new();
    if ctx.split {
        e.push(MenuEntry::Action(action("split", String::new(), None)));
    }
    if ctx.multi || ctx.zoomed {
        let mut z = action(if ctx.zoomed { "unzoom" } else { "zoom" }, String::new(), None);
        z.shortcut = Some(ctx.zoom_keys.clone());
        e.push(MenuEntry::Action(z));
    }
    if let Some(job) = &ctx.job {
        e.push(MenuEntry::Action(action("job", t(if job.set { "jobF6.menu.edit" } else { "jobF6.menu.set" }, None), None)));
        if job.set {
            e.push(MenuEntry::Action(action("job-clear", t("jobF6.menu.clear", None), None)));
        }
    }
    if ctx.compare {
        e.push(MenuEntry::Action(action("compare", t("compareF7.menuPane", None), None)));
    }
    e.push(MenuEntry::Action(action("close", t("workspace.close", None), None)));
    canonical_menu(e, t)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaneLayoutId {
    SplitRight,
    SplitDown,
    Focus,
    Swap,
    Zoom,
    Detach,
    Close,
}

impl PaneLayoutId {
    pub fn name(self) -> &'static str {
        LAYOUT_IDS[self as usize]
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PaneLayoutCtx {
    pub multi: bool,
    pub zoomed: bool,
    pub can_detach: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PaneLayoutLabels {
    #[serde(rename = "splitRight")]
    pub split_right: String,
    #[serde(rename = "splitDown")]
    pub split_down: String,
    pub focus: String,
    pub swap: String,
    pub zoom: String,
    pub unzoom: String,
    pub detach: String,
    pub close: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaneLayoutKeys {
    #[serde(rename = "splitRight")]
    pub split_right: String,
    #[serde(rename = "splitDown")]
    pub split_down: String,
    pub focus: String,
    pub swap: String,
    pub zoom: String,
    pub detach: String,
    pub close: String,
}

pub fn shortcut_text(bindings: &Bindings, id: &str, mac: bool) -> String {
    let keys = bindings.workspace_shortcuts(mac).into_iter().find(|s| s.id == id).map(|s| s.keys).unwrap_or_default();
    key_combo(&keys, mac)
}

pub fn detach_shortcut_text(mac: bool) -> String {
    key_combo(detach_keys(mac), mac)
}

pub fn pane_layout_keys(bindings: &Bindings, mac: bool) -> PaneLayoutKeys {
    let k = |id: &str| shortcut_text(bindings, id, mac);
    PaneLayoutKeys { split_right: k("wsSplitRight"), split_down: k("wsSplitDown"), focus: k("wsFocus"), swap: k("wsSwap"), zoom: k("wsZoom"), detach: detach_shortcut_text(mac), close: k("wsClose") }
}

pub fn pane_layout_entries(labels: &PaneLayoutLabels, bindings: &Bindings, mac: bool, ctx: &PaneLayoutCtx) -> Vec<MenuEntry> {
    let keys = pane_layout_keys(bindings, mac);
    let item = |id: PaneLayoutId, label: &str, key: &str| {
        let mut a = action(&format!("{PANE_LAYOUT_PREFIX}{}", id.name()), label.to_string(), None);
        a.shortcut = Some(key.to_string());
        MenuEntry::Action(a)
    };
    let mut out = vec![item(PaneLayoutId::SplitRight, &labels.split_right, &keys.split_right), item(PaneLayoutId::SplitDown, &labels.split_down, &keys.split_down)];
    if ctx.multi {
        out.push(sep());
        out.push(item(PaneLayoutId::Focus, &labels.focus, &keys.focus));
        out.push(item(PaneLayoutId::Swap, &labels.swap, &keys.swap));
    }
    out.push(sep());
    if ctx.multi || ctx.zoomed {
        out.push(item(PaneLayoutId::Zoom, if ctx.zoomed { &labels.unzoom } else { &labels.zoom }, &keys.zoom));
    }
    if ctx.can_detach {
        out.push(item(PaneLayoutId::Detach, &labels.detach, &keys.detach));
    }
    out.push(item(PaneLayoutId::Close, &labels.close, &keys.close));
    out
}

pub fn pane_layout_id(id: &str) -> Option<PaneLayoutId> {
    let rest = id.strip_prefix(PANE_LAYOUT_PREFIX)?;
    let at = LAYOUT_IDS.iter().position(|x| *x == rest)?;
    serde_json::from_value(json!(LAYOUT_IDS[at])).ok()
}
