use serde::Deserialize;
use serde_json::json;

use super::menus::{action, sep, MenuAction, MenuEntry, Translate};
use super::pane_menu::canonical_menu;
use crate::notify::level::NotifyLevel;

pub const NEW_CHOICES: [&str; 5] = ["claude", "codex", "deepseek", "shell", "browser"];
const M: &str = "workspace.rail.menu.";

pub fn new_choices(deepseek: bool) -> Vec<&'static str> {
    NEW_CHOICES.iter().copied().filter(|c| *c != "deepseek" || deepseek).collect()
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Viewers {
    pub file: bool,
    pub changes: bool,
    pub log: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutRef {
    pub id: String,
    pub name: String,
    pub open_on_start: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectMenuCtx {
    pub mac: bool,
    pub dir: Option<String>,
    pub home: bool,
    pub live: bool,
    pub anchored: bool,
    pub viewers: Viewers,
    pub scripts: bool,
    pub run: bool,
    pub layouts: Option<Vec<LayoutRef>>,
    pub explorer: bool,
    pub env: Option<bool>,
    pub i18n: Option<bool>,
    pub perms: Option<bool>,
    pub build_clean: Option<bool>,
    pub gh_issue: Option<bool>,
    pub wt_sweep: Option<bool>,
    pub handoff_ago: Option<String>,
    pub reveal: bool,
    pub can_up: bool,
    pub can_down: bool,
    pub collapsed: bool,
    pub deepseek: Option<bool>,
    pub kind: Option<String>,
    pub notify: Option<NotifyLevel>,
}

pub fn project_kind_of(kinds: &[String], detected: bool) -> Option<&'static str> {
    if !detected {
        return None;
    }
    Some(if kinds.iter().any(|k| k == "flutter") {
        "flutter"
    } else if kinds.iter().any(|k| k == "android") {
        "android"
    } else {
        "other"
    })
}

fn item(id: &str, label: String) -> MenuEntry {
    MenuEntry::Action(action(id, label, None))
}

fn parent(id: &str, label: String, children: Vec<MenuEntry>) -> MenuEntry {
    let mut a = action(id, label, None);
    a.children = Some(children);
    MenuEntry::Action(a)
}

fn full(mut a: MenuAction, disabled: Option<bool>, hint: Option<String>, shortcut: Option<&str>) -> MenuEntry {
    a.disabled = disabled;
    a.hint = hint;
    a.shortcut = shortcut.map(String::from);
    MenuEntry::Action(a)
}

fn choice_label(c: &str, t: Translate<'_>) -> String {
    t(&if c == "browser" { "workspace.open.browser".to_string() } else { format!("workspace.preset.{c}") }, None)
}

pub fn project_menu(ctx: &ProjectMenuCtx, t: Translate<'_>) -> Vec<MenuEntry> {
    let has_dir = ctx.dir.as_deref().is_some_and(|d| !d.is_empty());
    let no_dir = !has_dir;
    let mut new_kids: Vec<MenuEntry> = new_choices(ctx.deepseek == Some(true)).into_iter().map(|c| item(&format!("new:{c}"), choice_label(c, t))).collect();
    if ctx.viewers.file {
        new_kids.push(item("new:file", t("workspace.open.openFile", None)));
    }
    if ctx.viewers.changes && has_dir {
        new_kids.push(item("new:changes", t("workspace.open.changes", None)));
    }
    if ctx.viewers.log && has_dir {
        new_kids.push(item("new:log", t("workspace.log.open", None)));
    }
    let mut entries: Vec<MenuEntry> = Vec::new();
    if has_dir || ctx.home {
        entries.push(parent("new", t(&format!("{M}newTab"), None), new_kids));
    }
    if ctx.run && has_dir {
        entries.push(item("run", t("run.open", None)));
    }
    if let (Some(ago), true) = (ctx.handoff_ago.as_deref().filter(|a| !a.is_empty()), has_dir) {
        entries.push(item("handoff", t("handoffMoveV122.menu", Some(&json!({ "ago": ago })))));
    }
    let mobile = matches!(ctx.kind.as_deref(), None | Some("android" | "flutter"));
    let mut tools: Vec<MenuEntry> = Vec::new();
    if has_dir {
        let on = |v: Option<bool>| v == Some(true);
        if ctx.scripts {
            tools.push(item("scripts", t("workspace.scripts.open", None)));
        }
        if ctx.explorer {
            tools.push(item("plan", t("workspace.plan.open", None)));
        }
        if on(ctx.env) {
            tools.push(item("env", t("workspace.envCheck.open", None)));
        }
        if on(ctx.i18n) {
            tools.push(item("i18n", t("workspace.i18nScan.open", None)));
        }
        if on(ctx.perms) && mobile {
            tools.push(item("perms", t("permAdvisor.open", None)));
        }
        if on(ctx.build_clean) && !ctx.home {
            tools.push(item("build-clean", t("buildClean.open", None)));
        }
        if on(ctx.gh_issue) && !ctx.home {
            tools.push(item("gh-issue", t("v117git.issue.menu", None)));
        }
        if on(ctx.wt_sweep) && !ctx.home {
            tools.push(item("wt-sweep", t("v117git.sweep.menu", None)));
        }
    }
    if !tools.is_empty() {
        entries.push(parent("tools", t(&format!("{M}tools"), None), tools));
    }
    if let (Some(layouts), true) = (&ctx.layouts, has_dir) {
        let mut kids = vec![item("layout-save", t("workspace.layouts.save", None))];
        if !layouts.is_empty() {
            kids.push(item("layout-manage", t("workspace.layouts.manage", None)));
            kids.push(sep());
        }
        for l in layouts {
            let hint = (l.open_on_start == Some(true)).then(|| t("workspace.layouts.onStart", None));
            kids.push(full(action(&format!("layout:{}", l.id), l.name.clone(), None), None, hint, None));
        }
        entries.push(parent("layouts", t(&format!("{M}layouts"), None), kids));
    }
    if let (Some(level), true) = (ctx.notify, has_dir) {
        let kids = [NotifyLevel::All, NotifyLevel::Waiting, NotifyLevel::Off]
            .into_iter()
            .map(|l| {
                let name = match l {
                    NotifyLevel::All => "all",
                    NotifyLevel::Waiting => "waiting",
                    NotifyLevel::Off => "off",
                };
                full(action(&format!("notify:{name}"), t(&format!("projectNotify.{name}"), None), None), None, (l == level).then(|| "✓".to_string()), None)
            })
            .collect();
        entries.push(parent("notify", t("projectNotify.menu", None), kids));
    }
    if !entries.is_empty() {
        entries.push(sep());
    }
    let unanchored = (!ctx.anchored).then(|| t(&format!("{M}noPane"), None));
    if ctx.explorer {
        entries.push(full(action("explorer", t(&format!("{M}showExplorer"), None), None), Some(!ctx.anchored || no_dir), unanchored, None));
    }
    entries.push(full(action("copy-path", t(&format!("{M}copyPath"), None), None), Some(no_dir), None, None));
    if ctx.reveal {
        entries.push(full(action("reveal", t(&format!("{M}{}", if ctx.mac { "finder" } else { "fileManager" }), None), None), Some(no_dir), None, None));
    }
    entries.push(sep());
    entries.push(full(action("move-up", t(&format!("{M}moveUp"), None), None), Some(!ctx.can_up), None, Some(if ctx.mac { "⌥↑" } else { "Alt+↑" })));
    entries.push(full(action("move-down", t(&format!("{M}moveDown"), None), None), Some(!ctx.can_down), None, Some(if ctx.mac { "⌥↓" } else { "Alt+↓" })));
    entries.push(full(action("toggle", t(&format!("{M}{}", if ctx.collapsed { "expand" } else { "collapse" }), None), None), None, None, Some(if ctx.collapsed { "→" } else { "←" })));
    entries.push(sep());
    if ctx.live {
        entries.push(item("close-project", t("workspace.rail.closeProject", None)));
    } else {
        entries.push(item("forget", t(&format!("{M}forget"), None)));
    }
    entries
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MoveTarget {
    pub key: String,
    pub title: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RowMenuCtx {
    pub deepseek: Option<bool>,
    pub tab_row: bool,
    pub cwd: Option<String>,
    pub explorer: bool,
    pub agent: bool,
    pub linked: bool,
    pub context: Option<bool>,
    pub others: f64,
    pub targets: Vec<MoveTarget>,
    pub compact: Option<String>,
    pub telegram: Option<String>,
    pub telegram_open: Option<bool>,
    pub turn_changes: Option<f64>,
    pub fork: Option<bool>,
}

pub fn compact_entry(state: Option<&str>, t: Translate<'_>) -> Vec<MenuEntry> {
    const C: &str = "workspace.compact.";
    match state.filter(|s| !s.is_empty()) {
        None => Vec::new(),
        Some("running") => vec![item("compact-cancel", t(&format!("{C}cancel"), None))],
        Some(s) => {
            let key = if s == "ready" { format!("{C}hint") } else { format!("{C}block.{s}") };
            vec![full(action("compact", t(&format!("{C}menu"), None), None), Some(s != "ready"), Some(t(&key, None)), None)]
        }
    }
}

fn split_kids(dir: &str, deepseek: bool, t: Translate<'_>) -> Vec<MenuEntry> {
    let mut kids: Vec<MenuEntry> = new_choices(deepseek).into_iter().map(|c| item(&format!("split:{dir}:{c}"), choice_label(c, t))).collect();
    kids.push(item(&format!("split:{dir}:project"), t("splitV97.otherProject", None)));
    kids
}

pub fn row_menu(ctx: &RowMenuCtx, t: Translate<'_>) -> Vec<MenuEntry> {
    let has_cwd = ctx.cwd.as_deref().is_some_and(|c| !c.is_empty());
    let ds = ctx.deepseek == Some(true);
    let no_targets = ctx.targets.is_empty();
    let move_to = {
        let mut a = action("move-to", t("workspace.tabActions.moveTo", None), None);
        a.disabled = Some(no_targets);
        a.hint = no_targets.then(|| t("workspace.tabActions.noTargets", None));
        a.children = (!no_targets).then(|| ctx.targets.iter().map(|x| item(&format!("move-to:{}", x.key), x.title.clone())).collect());
        MenuEntry::Action(a)
    };
    let mut e: Vec<MenuEntry> = vec![
        item("focus", t(&format!("{M}focus"), None)),
        sep(),
        parent("split-right", t(&format!("{M}splitRight"), None), split_kids("row", ds, t)),
        parent("split-down", t(&format!("{M}splitDown"), None), split_kids("col", ds, t)),
        sep(),
        full(action("rename-tab", t("workspace.railGroup.renameTab", None), None), None, None, Some("F2")),
        move_to,
        full(action("move-out", t("workspace.tabActions.moveOut", None), None), Some(ctx.tab_row || ctx.others == 0.0), None, None),
        sep(),
        full(action("copy-cwd", t(&format!("{M}copyCwd"), None), None), Some(!has_cwd), None, None),
    ];
    if ctx.explorer {
        e.push(full(action("explorer", t(&format!("{M}showExplorer"), None), None), Some(!has_cwd), None, None));
    }
    if let (true, Some(n)) = (ctx.agent, ctx.turn_changes) {
        let hint = if n > 0.0 { crate::js::js_num(n) } else { t("v104.turnChanges.menuNone", None) };
        e.push(full(action("changesOfTurn", t("v104.turnChanges.menu", None), None), Some(n == 0.0 || !has_cwd), Some(hint), None));
    }
    if ctx.agent {
        e.push(full(action("monitor", t(&format!("{M}showInMonitor"), None), None), Some(!ctx.linked), (!ctx.linked).then(|| t(&format!("{M}notLinked"), None)), None));
    }
    if let (true, Some(fork)) = (ctx.agent, ctx.fork) {
        e.push(full(action("fork", t("forkV117.menu", None), None), Some(!fork), (!fork).then(|| t("forkV117.unavailable", None)), None));
    }
    if ctx.context == Some(true) && has_cwd {
        e.push(item("context", t("ctxSources.open", None)));
    }
    if let Some(tg) = ctx.telegram.as_deref().filter(|s| !s.is_empty()) {
        e.push(item("telegram-link", t(if tg == "linked" { "telegram.connect.menuLinked" } else { "telegram.connect.menu" }, None)));
    }
    if ctx.telegram_open == Some(true) {
        e.push(item("telegram-open", t("telegram.connect.menuOpen", None)));
    }
    let compact = compact_entry(ctx.compact.as_deref(), t);
    if !compact.is_empty() {
        e.push(sep());
        e.extend(compact);
    }
    e.push(sep());
    e.push(item("close", t(&format!("{M}{}", if ctx.tab_row { "closeTab" } else { "close" }), None)));
    e.push(full(action("close-others", t(&format!("{M}closeOthers"), None), None), Some(ctx.tab_row || ctx.others == 0.0), None, None));
    canonical_menu(e, t)
}

pub fn group_menu(folded: bool, t: Translate<'_>) -> Vec<MenuEntry> {
    let toggle = if folded {
        full(action("unfold", t("workspace.tabActions.unfold", None), None), None, None, Some("→"))
    } else {
        full(action("fold", t("workspace.tabActions.fold", None), None), None, None, Some("←"))
    };
    vec![
        item("open", t("workspace.tabActions.open", None)),
        full(action("rename", t("workspace.tabActions.rename", None), None), None, None, Some("F2")),
        toggle,
        item("ungroup", t("workspace.tabActions.ungroup", None)),
        sep(),
        item("close", t("workspace.tabActions.close", None)),
    ]
}

pub fn empty_menu(open: bool, any: bool, auto_collapse: bool, t: Translate<'_>) -> Vec<MenuEntry> {
    let mut e: Vec<MenuEntry> = Vec::new();
    if open {
        e.push(item("open-project", t("workspace.rail.openProject", None)));
    }
    if any {
        if !e.is_empty() {
            e.push(sep());
        }
        e.push(item("collapse-others", t("railCollapse.others", None)));
        e.push(item("collapse-all", t(&format!("{M}collapseAll"), None)));
        e.push(item("expand-all", t(&format!("{M}expandAll"), None)));
        e.push(sep());
        e.push(full(action("auto-collapse", t("railCollapse.auto", None), None), None, Some(t(if auto_collapse { "railCollapse.on" } else { "railCollapse.off" }, None)), None));
    }
    e
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MenuKeyEvent {
    pub key: String,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub alt_key: bool,
}

pub fn is_menu_key(e: &MenuKeyEvent) -> bool {
    !e.ctrl_key && !e.alt_key && !e.meta_key && ((e.key == "ContextMenu" && !e.shift_key) || (e.key == "F10" && e.shift_key))
}
