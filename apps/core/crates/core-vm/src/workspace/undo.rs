use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::layout::leaves;
use super::model::Tab;

pub const LAYOUT_UNDO_MS: u64 = 5000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutSnapshot {
    pub tabs: Vec<Tab>,
    pub projects: BTreeMap<String, Option<String>>,
    pub active: Option<String>,
    pub sig: String,
}

fn shape_of(t: &Tab) -> Tab {
    Tab { folded: (t.folded == Some(true)).then_some(true), ..t.clone() }
}

pub fn layout_signature(tabs: &[Tab]) -> String {
    let shaped: Vec<Tab> = tabs.iter().map(shape_of).collect();
    serde_json::to_string(&shaped).unwrap_or_default()
}

pub fn snapshot_layout<'a>(tabs: &[Tab], panes: impl IntoIterator<Item = (&'a str, Option<&'a str>)>, active: Option<&str>) -> LayoutSnapshot {
    let projects = panes.into_iter().map(|(k, p)| (k.to_string(), p.map(str::to_string))).collect();
    let shaped: Vec<Tab> = tabs.iter().map(shape_of).collect();
    let sig = serde_json::to_string(&shaped).unwrap_or_default();
    LayoutSnapshot { tabs: shaped, projects, active: active.map(str::to_string), sig }
}

fn utf16_sort(v: &mut [String]) {
    v.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

pub fn snapshot_panes(tabs: &[Tab]) -> Vec<String> {
    let mut out: Vec<String> = tabs.iter().flat_map(|t| leaves(&t.root)).collect();
    utf16_sort(&mut out);
    out
}

pub fn same_pane_set(tabs: &[Tab], keys: &[String]) -> bool {
    let a = snapshot_panes(tabs);
    let mut b = keys.to_vec();
    utf16_sort(&mut b);
    a == b
}

pub fn clone_tabs(tabs: &[Tab]) -> Vec<Tab> {
    tabs.iter().map(shape_of).collect()
}

#[derive(Clone, Debug, Default)]
pub struct LayoutUndo {
    entry: Option<(LayoutSnapshot, String)>,
}

impl LayoutUndo {
    pub fn record(&mut self, before: LayoutSnapshot, after_sig: &str) -> bool {
        if before.sig == after_sig {
            return false;
        }
        self.entry = Some((before, after_sig.to_string()));
        true
    }

    pub fn can_undo(&self, current_sig: &str, pane_keys: &[String]) -> bool {
        self.entry.as_ref().is_some_and(|(before, after)| after == current_sig && same_pane_set(&before.tabs, pane_keys))
    }

    pub fn take(&mut self, current_sig: &str, pane_keys: &[String]) -> Option<LayoutSnapshot> {
        if !self.can_undo(current_sig, pane_keys) {
            return None;
        }
        self.entry.take().map(|(before, _)| before)
    }

    pub fn clear(&mut self) {
        self.entry = None;
    }

    pub fn pending(&self) -> Option<&LayoutSnapshot> {
        self.entry.as_ref().map(|(b, _)| b)
    }
}
