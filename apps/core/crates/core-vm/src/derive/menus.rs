use serde::Serialize;
use serde_json::{json, Value};

use crate::remote::num_value;
use crate::shortcuts::key_combo;

pub const CARD_ACTION: &str = "card:";
pub const GO_PEER: &str = "go-peer:";
pub const PEER_MENU_FLAT: usize = 4;

pub type Translate<'a> = &'a dyn Fn(&str, Option<&Value>) -> String;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MenuEntry {
    Separator { separator: bool },
    Action(MenuAction),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuAction {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap_hint: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<MenuEntry>>,
}

pub fn sep() -> MenuEntry {
    MenuEntry::Separator { separator: true }
}

pub fn action(id: &str, label: String, icon: Option<&'static str>) -> MenuAction {
    MenuAction { id: id.to_string(), label, icon, shortcut: None, disabled: None, hint: None, wrap_hint: None, children: None }
}

fn entry(id: &str, label: String, icon: Option<&'static str>) -> MenuEntry {
    MenuEntry::Action(action(id, label, icon))
}

fn disabled(mut a: MenuAction, on: bool) -> MenuEntry {
    a.disabled = Some(on);
    MenuEntry::Action(a)
}

pub fn flatten_ids(entries: &[MenuEntry]) -> Vec<&str> {
    entries.iter().filter_map(|e| if let MenuEntry::Action(a) = e { Some(a.id.as_str()) } else { None }).collect()
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CardInfo {
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CardMenuState {
    pub ended: bool,
    pub codex: bool,
    pub pinned: bool,
    pub starred: bool,
    pub has_cwd: bool,
    pub tools: Option<bool>,
    pub tree: Option<bool>,
    pub fork: Option<bool>,
    pub has_note: bool,
    pub has_alias: bool,
    pub waiting: bool,
    pub snoozed: bool,
    pub snooze_choices: Vec<f64>,
    pub info: Vec<CardInfo>,
    pub original_title: String,
    pub title: String,
}

pub struct CardMenu {
    pub head: Vec<MenuEntry>,
    pub tail: Vec<MenuEntry>,
}

pub fn card_action_of(id: &str) -> Option<&str> {
    id.strip_prefix(CARD_ACTION)
}

fn open_app_key(app: &str, mac: bool) -> &str {
    if app == "explorer" && mac {
        "finder"
    } else {
        app
    }
}

fn act(a: &str) -> String {
    format!("{CARD_ACTION}{a}")
}

pub fn card_menu(s: &CardMenuState, t: Translate<'_>, open_apps: &[String], mac: bool) -> CardMenu {
    let mut head: Vec<MenuEntry> = Vec::new();
    if !s.codex {
        head.push(entry(&act("rename"), t("terminal.rename", None), Some("Pencil")));
        if s.has_alias {
            head.push(entry(&act("reset-name"), t("terminal.renameReset", Some(&json!({ "title": s.original_title }))), Some("RotateCcw")));
        }
        head.push(entry(&act("note"), t(if s.has_note { "terminal.noteEdit" } else { "terminal.noteAdd" }, None), Some("StickyNote")));
    }
    if !s.ended {
        head.push(entry(&act("pin"), t(if s.pinned { "terminal.unpin" } else { "terminal.pin" }, None), Some(if s.pinned { "PinOff" } else { "Pin" })));
    }
    if let Some(fork) = s.fork {
        let mut a = action(&act("fork"), t("forkV117.menu", None), Some("GitFork"));
        a.hint = (!fork).then(|| t("forkV117.unavailable", None));
        head.push(disabled(a, !fork));
    }
    if s.tree == Some(true) {
        head.push(entry(&act("tree"), t("monitorV88.viewTree", None), Some("Network")));
    }
    if s.has_cwd && !s.codex {
        head.push(entry(&act("star"), t(if s.starred { "favorites.unstar" } else { "favorites.star" }, None), Some("Star")));
    }
    if s.has_cwd {
        for app in open_apps {
            let app_label = t(&format!("open.app.{}", open_app_key(app, mac)), None);
            head.push(entry(&act(&format!("open:{app}")), t("open.title", Some(&json!({ "app": app_label }))), Some(if app == "vscode" { "Code" } else { "FolderOpen" })));
        }
    }
    if s.tools == Some(true) && s.has_cwd && !s.codex && !s.ended {
        head.push(entry(&act("tools"), t("sessionTools.menu", None), Some("Blocks")));
    }
    if s.waiting && !s.ended {
        if s.snoozed {
            head.push(entry(&act("unsnooze"), t("snooze.undo", None), Some("BellRing")));
        } else {
            let mut a = action("card:snooze", t("snooze.label", None), Some("BellOff"));
            a.children = Some(s.snooze_choices.iter().map(|n| entry(&act(&format!("snooze:{}", crate::js::js_num(*n))), t("snooze.minutes", Some(&json!({ "n": num_value(*n) }))), None)).collect());
            head.push(MenuEntry::Action(a));
        }
    }
    if !s.info.is_empty() {
        head.push(sep());
        for i in &s.info {
            let icon = if i.kind == "usage" { "Cpu" } else { "Snowflake" };
            head.push(disabled(action(&format!("card:info-{}", i.kind), i.label.clone(), Some(icon)), true));
        }
    }
    let tail = if s.ended { vec![sep(), entry(&act("dismiss"), t("terminal.dismiss", Some(&json!({ "title": s.title }))), Some("Trash2"))] } else { Vec::new() };
    CardMenu { head, tail }
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Peer {
    pub terminal_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NodeMenuState {
    pub scope: String,
    pub agent: bool,
    pub workspace: String,
    pub can_jump: bool,
    pub session_id: bool,
    pub cwd: bool,
    pub branch: bool,
    pub description: bool,
    pub children: f64,
    pub collapsed: bool,
    pub picked: f64,
    pub details_open: bool,
    pub peers: Option<Vec<Peer>>,
}

pub fn peer_target(id: &str) -> Option<&str> {
    id.strip_prefix(GO_PEER).filter(|r| !r.is_empty())
}

pub fn node_menu(s: &NodeMenuState, t: Translate<'_>, mac: bool) -> Vec<MenuEntry> {
    let mut out: Vec<MenuEntry> = Vec::new();
    let map = s.scope == "map";
    let term = Some("SquareTerminal");
    match s.workspace.as_str() {
        "show" => {
            let mut a = action("show-in-workspace", t("workspace.reopen.show", None), term);
            a.shortcut = map.then(|| key_combo(&["Shift", "Enter"], mac));
            out.push(MenuEntry::Action(a));
        }
        "reopen" => out.push(entry("reopen", t("workspace.reopen.action", None), term)),
        "reopen-live" => {
            let mut confirm = action("reopen-confirm", t("workspace.reopen.confirm", None), None);
            confirm.hint = Some(t("workspace.reopen.liveWarning", None));
            confirm.wrap_hint = Some(true);
            let mut a = action("reopen", t("workspace.reopen.action", None), term);
            a.children = Some(vec![MenuEntry::Action(confirm)]);
            out.push(MenuEntry::Action(a));
        }
        "none" => {
            let mut a = action("reopen", t("workspace.reopen.action", None), term);
            a.hint = Some(t("agentMenu.noWorkspace", None));
            out.push(disabled(a, true));
        }
        _ => {}
    }
    if s.can_jump {
        out.push(entry("jump", t("terminal.jumpTitle", None), Some("AppWindow")));
    }
    if !out.is_empty() {
        out.push(sep());
    }
    let mut copy_summary = action("copy-summary", t("map.menu.copySummary", None), Some("ClipboardCopy"));
    copy_summary.shortcut = Some(key_combo(&["Mod", "C"], mac));
    out.push(disabled(copy_summary, !s.agent));
    let item = |id: &str, key: &str, off: bool| disabled(action(id, t(key, None), None), off);
    let mut kids = vec![
        item("copy-name", "map.menu.copyName", !s.agent),
        item("copy-agent-id", "map.menu.copyAgentId", !s.agent),
        item("copy-session-id", "map.menu.copySessionId", !s.session_id),
        item("copy-cwd", "map.menu.copyCwd", !s.cwd),
        item("copy-branch", "map.menu.copyBranch", !s.branch),
    ];
    if s.description {
        kids.push(entry("copy-description", t("map.menu.copyDescription", None), None));
    }
    kids.push(sep());
    kids.push(entry("copy-session-tree", t("map.menu.copySessionTree", None), None));
    let mut copy = action("copy", t("map.menu.copy", None), Some("Copy"));
    copy.children = Some(kids);
    out.push(MenuEntry::Action(copy));
    if map && s.picked > 1.0 {
        out.push(entry("copy-picked", t("map.menu.copyPicked", Some(&json!({ "n": num_value(s.picked) }))), Some("ListTree")));
    }
    if map || s.agent {
        out.push(sep());
    }
    if s.agent {
        let mut a = action("details", t(if s.details_open { "map.menu.hideDetails" } else { "agentMenu.details" }, None), Some("Info"));
        a.shortcut = map.then(|| key_combo(&["Enter"], mac));
        out.push(MenuEntry::Action(a));
    }
    if !map {
        return out;
    }
    out.push(entry("zoom-node", t("map.menu.zoomNode", None), Some("ScanSearch")));
    out.push(entry("show-session", t("agentMenu.focus", None), Some("Crosshair")));
    if s.children > 0.0 || s.collapsed {
        let mut a = action("toggle-subtree", t(if s.collapsed { "map.menu.expand" } else { "map.menu.collapse" }, None), Some(if s.collapsed { "ChevronsUpDown" } else { "ChevronsDownUp" }));
        a.shortcut = Some("Space".into());
        out.push(MenuEntry::Action(a));
    }
    let peers = s.peers.clone().unwrap_or_default();
    if !peers.is_empty() {
        out.push(sep());
        let items = |icon: Option<&'static str>| -> Vec<MenuEntry> {
            peers.iter().map(|p| entry(&format!("{GO_PEER}{}", p.terminal_id), t("peer.goTo", Some(&json!({ "name": p.name }))), icon)).collect()
        };
        if peers.len() <= PEER_MENU_FLAT {
            out.extend(items(Some("Mail")));
        } else {
            let mut a = action("go-peer", t("peerMap.goToMenu", None), Some("Mail"));
            a.children = Some(items(None));
            out.push(MenuEntry::Action(a));
        }
    }
    out
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CanvasMenuState {
    pub has_nodes: bool,
    pub any_collapsed: bool,
    pub any_parent: bool,
    pub hide_finished: bool,
}

pub fn canvas_menu(s: &CanvasMenuState, t: Translate<'_>, mac: bool) -> Vec<MenuEntry> {
    let mut fit = action("fit", t("map.fit", None), Some("Maximize"));
    fit.shortcut = Some("F".into());
    let mut find = action("find", t("map.find.open", None), Some("Search"));
    find.shortcut = Some(key_combo(&["Mod", "F"], mac));
    vec![
        disabled(fit, !s.has_nodes),
        disabled(action("reset-layout", t("map.reset", None), Some("LayoutGrid")), !s.has_nodes),
        sep(),
        disabled(action("expand-all", t("map.menu.expandAll", None), Some("ChevronsUpDown")), !s.any_collapsed),
        disabled(action("collapse-all", t("map.menu.collapseAll", None), Some("ChevronsDownUp")), !s.any_parent),
        entry("toggle-finished", t(if s.hide_finished { "map.showFinished" } else { "map.hideFinished" }, None), Some(if s.hide_finished { "Eye" } else { "EyeOff" })),
        sep(),
        disabled(action("copy-map", t("map.menu.copyMap", None), Some("ListTree")), !s.has_nodes),
        disabled(find, !s.has_nodes),
    ]
}
