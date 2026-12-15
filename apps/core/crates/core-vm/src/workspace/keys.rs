use serde::{Deserialize, Serialize};

use crate::shortcuts::{Bindings, CommandAction, KeyLike};

pub const DROP_TERM_KEYS: [&str; 10] = ["dropTerm", "quickOpen", "explorer", "search", "termSearch", "prompts", "recent", "bookmarks", "notes", "projects"];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct WorkspaceAction {
    pub t: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<i8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back: Option<bool>,
}

fn act(t: &str) -> Option<WorkspaceAction> {
    Some(WorkspaceAction { t: t.to_string(), ..Default::default() })
}

fn step(t: &str, step: i8) -> Option<WorkspaceAction> {
    Some(WorkspaceAction { t: t.to_string(), step: Some(step), ..Default::default() })
}

fn dir(t: &str, d: &str) -> Option<WorkspaceAction> {
    Some(WorkspaceAction { t: t.to_string(), dir: Some(d.to_string()), ..Default::default() })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct KeyEvent {
    #[serde(rename = "type")]
    pub kind: String,
    pub is_composing: bool,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub code: String,
    #[serde(skip)]
    pub alt_graph: bool,
}

impl KeyEvent {
    fn like(&self) -> KeyLike {
        KeyLike { code: self.code.clone(), ctrl_key: self.ctrl_key, alt_key: self.alt_key, shift_key: self.shift_key, meta_key: self.meta_key, alt_graph: self.alt_graph }
    }
}

pub struct KeyEnv<'a> {
    pub mac: bool,
    pub multi_pane: bool,
    pub groups: bool,
    pub next: bool,
    pub recording: bool,
    pub bindings: &'a Bindings,
}

pub fn pick_element_key(e: &KeyEvent, mac: bool, recording: bool) -> bool {
    if e.kind != "keydown" || e.is_composing || recording || e.code != "KeyC" || !e.shift_key || e.alt_key {
        return false;
    }
    if mac { e.meta_key && !e.ctrl_key } else { e.ctrl_key && !e.meta_key }
}

fn arrow(code: &str) -> Option<&'static str> {
    match code {
        "ArrowLeft" => Some("left"),
        "ArrowRight" => Some("right"),
        "ArrowUp" => Some("up"),
        "ArrowDown" => Some("down"),
        _ => None,
    }
}

fn page(code: &str) -> Option<i8> {
    match code {
        "PageUp" => Some(-1),
        "PageDown" => Some(1),
        _ => None,
    }
}

fn digit(code: &str) -> Option<usize> {
    code.strip_prefix("Digit").filter(|d| d.len() == 1).and_then(|d| d.parse::<usize>().ok()).filter(|d| *d >= 1)
}

pub fn workspace_action(e: &KeyEvent, env: &KeyEnv<'_>) -> Option<WorkspaceAction> {
    if e.kind != "keydown" || e.is_composing || env.recording {
        return None;
    }
    if let Some(CommandAction { t, dir, step }) = env.bindings.override_action(&e.like(), env.mac) {
        return Some(WorkspaceAction { t, dir, step, ..Default::default() });
    }
    let action = default_action(e, env)?;
    if env.bindings.is_rebound(&action.t, action.dir.as_deref(), env.mac) { None } else { Some(action) }
}

fn default_action(e: &KeyEvent, env: &KeyEnv<'_>) -> Option<WorkspaceAction> {
    let (ctrl, shift, alt, meta, code) = (e.ctrl_key, e.shift_key, e.alt_key, e.meta_key, e.code.as_str());
    let (mac, multi, groups, next) = (env.mac, env.multi_pane, env.groups, env.next);
    let ag = e.alt_graph;
    let side = match code {
        "ArrowLeft" => Some("left"),
        "ArrowRight" => Some("right"),
        _ => None,
    };
    if ctrl && alt && !meta && !ag {
        match (code, shift) {
            ("KeyG", false) => return act("addGroup"),
            ("KeyQ", false) => return act("asked"),
            ("KeyJ", false) => return act("oldestWait"),
            ("KeyF", false) => return act("termSearch"),
            ("KeyH", false) => return act("shareMode"),
            ("KeyA", false) if !mac => return act("accountNext"),
            _ => {}
        }
        if let (Some(s), true) = (side, groups) {
            return dir(if shift { "groupMove" } else { "groupFocus" }, s);
        }
    }
    let dg = digit(code);
    if code == "F11" && shift && !ctrl && !alt && !meta {
        return act("bookmarks");
    }
    if code == "Backquote" && ctrl && !shift && !alt && !meta {
        return act("dropTerm");
    }
    if code == "Period" && !shift && !alt && (if mac { meta && !ctrl } else { ctrl && !meta }) {
        return act("focusMode");
    }
    if mac {
        if ctrl && !meta && !alt && code == "Tab" {
            return step("mru", if shift { -1 } else { 1 });
        }
        if ctrl && !meta && !alt && code == "Minus" {
            return act(if shift { "navForward" } else { "navBack" });
        }
        if ctrl && alt && !meta && !shift && code == "KeyN" {
            return act("notes");
        }
        if ctrl && alt && !meta && code == "KeyP" {
            return Some(WorkspaceAction { t: "projects".into(), back: Some(shift), ..Default::default() });
        }
        if !meta || ctrl {
            return None;
        }
        return mac_action(code, shift, alt, next, multi, dg);
    }
    if meta {
        return None;
    }
    win_action(e, code, dg, next, multi, ag)
}

fn mac_action(code: &str, shift: bool, alt: bool, next: bool, multi: bool, dg: Option<usize>) -> Option<WorkspaceAction> {
    let plain = !shift && !alt;
    match code {
        "KeyT" if next && alt && !shift => return act("detachTab"),
        "KeyE" if !shift && !alt => return act("recent"),
        "KeyT" if plain => return act("newTab"),
        "KeyT" if shift && !alt => return act("reopen"),
        "Enter" if shift && !alt => return act("zoom"),
        "KeyA" if shift && !alt => return act("attention"),
        "KeyJ" if plain => return act("oldestWait"),
        "KeyA" if alt && !shift => return act("accountNext"),
        "KeyD" if !alt => return dir("split", if shift { "col" } else { "row" }),
        "KeyW" if plain => return act("closePane"),
        "KeyP" if plain => return act("quickOpen"),
        "KeyE" if shift && !alt => return act("explorer"),
        "KeyF" if shift && !alt => return act("search"),
        "KeyP" if shift && !alt => return act("prompts"),
        "BracketLeft" | "BracketRight" if shift && !alt => return step("cycleTab", if code == "BracketRight" { 1 } else { -1 }),
        _ => {}
    }
    if let (Some(s), true, false) = (page(code), shift, alt) {
        return step("moveTab", s);
    }
    if let (Some(d), true, true) = (dg, !shift, !alt) {
        return Some(WorkspaceAction { t: "tab".into(), index: Some(d - 1), ..Default::default() });
    }
    if let (Some(a), true, true) = (arrow(code), alt, multi) {
        return dir(if shift { "swap" } else { "focus" }, a);
    }
    None
}

fn win_action(e: &KeyEvent, code: &str, dg: Option<usize>, next: bool, multi: bool, ag: bool) -> Option<WorkspaceAction> {
    let (ctrl, shift, alt) = (e.ctrl_key, e.shift_key, e.alt_key);
    if ctrl && shift && !alt {
        match code {
            "KeyT" => return act("newTab"),
            "KeyW" => return act("closePane"),
            "KeyZ" => return act("reopen"),
            "Enter" => return act("zoom"),
            "KeyA" => return act("attention"),
            "KeyP" => return act("quickOpen"),
            "KeyE" => return act("explorer"),
            _ => {}
        }
        if let Some(s) = page(code) {
            return step("moveTab", s);
        }
    }
    if alt && shift && !ctrl {
        match code {
            "KeyD" => return act("split"),
            "KeyF" => return act("search"),
            "KeyP" => return act("prompts"),
            "KeyE" => return act("recent"),
            "Equal" | "NumpadAdd" => return dir("split", "row"),
            "Minus" | "NumpadSubtract" => return dir("split", "col"),
            _ => {}
        }
    }
    if ctrl && alt && !shift && (code == "ArrowLeft" || code == "ArrowRight") && !ag {
        return act(if code == "ArrowLeft" { "navBack" } else { "navForward" });
    }
    if ctrl && !alt && code == "Tab" {
        return step("mru", if shift { -1 } else { 1 });
    }
    if let (Some(s), true, false, false) = (page(code), ctrl, alt, shift) {
        return step("cycleTab", s);
    }
    if ctrl && alt && !shift && !ag {
        if let Some(d) = dg {
            return Some(WorkspaceAction { t: "tab".into(), index: Some(d - 1), ..Default::default() });
        }
        if code == "KeyN" {
            return act("notes");
        }
        if next && code == "KeyT" {
            return act("detachTab");
        }
    }
    if ctrl && alt && code == "KeyP" && !ag {
        return Some(WorkspaceAction { t: "projects".into(), back: Some(shift), ..Default::default() });
    }
    if let (Some(a), true, false, true) = (arrow(code), alt, ctrl, multi) {
        return dir(if shift { "swap" } else { "focus" }, a);
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MarkKeyAction {
    pub t: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<i8>,
}

pub fn mark_key_action(e: &KeyEvent, mac: bool) -> Option<MarkKeyAction> {
    if e.kind != "keydown" || e.is_composing || e.shift_key || e.meta_key || !e.ctrl_key || !e.alt_key {
        return None;
    }
    if !mac && e.alt_graph {
        return None;
    }
    match e.code.as_str() {
        "KeyM" => Some(MarkKeyAction { t: "toggle".into(), dir: None }),
        "ArrowUp" => Some(MarkKeyAction { t: "jump".into(), dir: Some(-1) }),
        "ArrowDown" => Some(MarkKeyAction { t: "jump".into(), dir: Some(1) }),
        _ => None,
    }
}

pub fn history_key(e: &KeyEvent, mac: bool) -> bool {
    if e.kind != "keydown" || e.is_composing || e.code != "KeyR" || e.shift_key || e.alt_key || !e.ctrl_key {
        return false;
    }
    mac || !e.meta_key
}
