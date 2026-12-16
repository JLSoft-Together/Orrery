use serde::{Deserialize, Serialize};

use super::tree::TreeRow;
use crate::run::lib_versions::depfile_kind;

const M: &str = "workspace.explorer.menu.";
const RUN_FILES: [&str; 5] = ["pubspec.yaml", "build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"];

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ComparePick {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CompareCtx {
    pub selected: Option<ComparePick>,
    #[serde(rename = "self")]
    pub is_self: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct DiskCtx {
    pub open: bool,
    pub clean: bool,
    #[serde(default)]
    pub movable: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ExplorerMenuCtx {
    pub mac: bool,
    pub repo: bool,
    pub changed: bool,
    pub run: bool,
    pub compare: Option<CompareCtx>,
    pub apk: bool,
    pub strings: bool,
    pub libs: bool,
    pub disk: Option<DiskCtx>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerMenuItem {
    pub id: String,
    pub label_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_param: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint_key: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<ExplorerMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ExplorerMenuEntry {
    Separator { separator: bool },
    Item(ExplorerMenuItem),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExplorerKey {
    Rename,
    Trash,
    OpenSplit,
    Menu,
}

pub struct KeyInput<'a> {
    pub key: &'a str,
    pub shift: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
}

fn item(id: &str, label_key: String) -> ExplorerMenuItem {
    ExplorerMenuItem { id: id.to_string(), label_key, name_param: None, shortcut: None, disabled: false, hint_key: None, children: Vec::new() }
}

fn leaf(id: &str, key: &str) -> ExplorerMenuItem {
    item(id, format!("{M}{key}"))
}

fn sep() -> ExplorerMenuEntry {
    ExplorerMenuEntry::Separator { separator: true }
}

fn is_dir_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

fn segments(p: &str) -> Vec<&str> {
    p.split(is_dir_sep).collect()
}

pub fn is_run_config_path(p: &str) -> bool {
    let segs = segments(p);
    let n = segs.len();
    let inner = (1..n.saturating_sub(1)).any(|i| segs[i].eq_ignore_ascii_case(".agent-monitor") && segs.get(i + 1).is_some_and(|s| s.eq_ignore_ascii_case("run")));
    let end = n >= 2 && segs[n - 1].eq_ignore_ascii_case(".agent-monitor");
    inner || end
}

pub fn is_git_data_path(p: &str) -> bool {
    let segs = segments(p);
    segs.iter().enumerate().any(|(i, s)| i > 0 && s.eq_ignore_ascii_case(".git"))
}

pub fn risk_hint_key(p: &str) -> Option<String> {
    if is_git_data_path(p) {
        return Some(format!("{M}gitHint"));
    }
    is_run_config_path(p).then(|| format!("{M}runConfigHint"))
}

pub fn is_runnable_row(row: &TreeRow) -> bool {
    row.depth == 0 || (row.directory && !row.out_of_root) || RUN_FILES.contains(&row.name.to_lowercase().as_str())
}

fn is_strings_path(name: &str, directory: bool) -> bool {
    let n = name.to_lowercase();
    if directory {
        return matches!(n.as_str(), "res" | "l10n" | "locales" | "i18n" | "lang") || n == "values" || n.starts_with("values-");
    }
    n == "strings.xml" || n.ends_with(".arb") || n == "l10n.yaml"
}

fn is_apk(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".apk") || n.ends_with(".aab")
}

pub fn explorer_menu(row: &TreeRow, ctx: &ExplorerMenuCtx) -> Vec<ExplorerMenuEntry> {
    use ExplorerMenuEntry::Item;
    let is_root = row.depth == 0;
    let hint = if is_root { None } else { risk_hint_key(&row.path) };
    let mac = ctx.mac;
    let pick = |m: &'static str, w: &'static str| if mac { m } else { w }.to_string();
    let mut new = leaf("new", "new");
    new.children = vec![leaf("new-file", "newFile"), leaf("new-folder", "newFolder")];
    let mut copy = leaf("copy-ref", "copyRef");
    copy.children = vec![leaf("copy-abs", "copyAbs"), leaf("copy-rel", "copyRel"), leaf("copy-name", "copyName")];
    let mut rename = leaf("rename", "rename");
    rename.shortcut = Some(pick("⇧F6", "Shift+F6"));
    rename.disabled = is_root;
    rename.hint_key = hint.clone();
    let mut trash = leaf("trash", "trash");
    trash.shortcut = Some(pick("⌘⌫", "Delete"));
    trash.disabled = is_root;
    trash.hint_key = hint;
    let mut split = leaf("open-split", "openSplit");
    split.shortcut = Some(pick("⇧↩", "Shift+Enter"));
    split.disabled = row.directory || row.out_of_root;
    let mut open_in = leaf("open-in", "openIn");
    open_in.children = vec![leaf("reveal", if mac { "finder" } else { "explorer" }), leaf("terminal", "terminal")];
    let mut out = vec![Item(new), sep(), Item(copy), sep(), Item(rename), Item(trash), sep(), Item(split), Item(open_in)];
    if ctx.run && is_runnable_row(row) {
        out.push(Item(leaf("run", "run")));
    }
    if ctx.apk && !row.directory && is_apk(&row.name) {
        out.push(Item(item("apk-size", "apkSize.menu".into())));
    }
    if ctx.strings && !row.out_of_root && is_strings_path(&row.name, row.directory) {
        out.push(Item(item("strings", "stringsTable.menu".into())));
    }
    if ctx.libs && !row.directory && !row.out_of_root && depfile_kind(&row.name).is_some() {
        out.push(Item(item("lib-updates", "libUpdates.menu".into())));
    }
    if let Some(d) = &ctx.disk {
        let movable = d.movable && !is_root;
        if row.directory && !row.out_of_root && (d.open || d.clean || movable) {
            out.push(sep());
            if d.open {
                out.push(Item(item("disk-open", "diskSizes.menuOpen".into())));
            }
            if d.clean {
                out.push(Item(item("disk-clean", "diskSizes.menuClean".into())));
            }
            if movable {
                out.push(Item(item("disk-move", "diskSizes.menuMove".into())));
            }
        }
    }
    if let (Some(c), false) = (&ctx.compare, row.directory) {
        out.push(sep());
        out.push(Item(if c.is_self { leaf("compare-clear", "compareClear") } else { leaf("compare-select", "compareSelect") }));
        if let (Some(sel), false) = (&c.selected, c.is_self) {
            let mut with = leaf("compare-with", "compareWith");
            with.name_param = Some(sel.name.clone());
            out.push(Item(with));
        }
        out.push(Item(leaf("compare-clipboard", "compareClipboard")));
    }
    if ctx.repo {
        let mut diff = leaf("show-diff", "showDiff");
        diff.shortcut = Some(pick("⌥⌘D", "Ctrl+D"));
        diff.disabled = !ctx.changed;
        let mut git = leaf("git", "git");
        git.children = vec![diff];
        out.push(sep());
        out.push(Item(git));
    }
    out.push(sep());
    out.push(Item(leaf("reload", "reload")));
    out
}

pub fn explorer_key(e: &KeyInput, mac: bool) -> Option<ExplorerKey> {
    let no_mods = !e.ctrl && !e.alt && !e.meta;
    if e.key == "F6" && e.shift && no_mods {
        return Some(ExplorerKey::Rename);
    }
    let trash = if mac { e.key == "Backspace" && e.meta && !e.ctrl && !e.alt && !e.shift } else { e.key == "Delete" && no_mods && !e.shift };
    if trash {
        return Some(ExplorerKey::Trash);
    }
    if e.key == "Enter" && e.shift && no_mods {
        return Some(ExplorerKey::OpenSplit);
    }
    if (e.key == "ContextMenu" && no_mods && !e.shift) || (e.key == "F10" && e.shift && no_mods) {
        return Some(ExplorerKey::Menu);
    }
    None
}
