use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShortcutDef {
    pub id: String,
    pub keys: Vec<String>,
    pub group: &'static str,
}

fn def(group: &'static str, id: &str, keys: &[&str]) -> ShortcutDef {
    ShortcutDef { id: id.to_string(), keys: keys.iter().map(|k| k.to_string()).collect(), group }
}

type Row = (&'static str, &'static [&'static str]);

const MAC: &[Row] = &[
    ("wsNew", &["Mod", "T"]),
    ("wsSplitRight", &["Mod", "D"]),
    ("wsSplitDown", &["Mod", "Shift", "D"]),
    ("wsClose", &["Mod", "W"]),
    ("wsReopen", &["Mod", "Shift", "T"]),
    ("wsZoom", &["Mod", "Shift", "Enter"]),
    ("wsAttention", &["Mod", "Shift", "A"]),
    ("wsAsked", &["Ctrl", "Alt", "Q"]),
    ("wsOldestWait", &["Ctrl", "Alt", "J"]),
    ("wsOldestWait", &["Mod", "J"]),
    ("wsMru", &["Ctrl", "Tab"]),
    ("wsCycle", &["Mod", "Shift", "[", "]"]),
    ("wsMoveTab", &["Mod", "Shift", "PgUp", "PgDn"]),
    ("wsTab", &["Mod", "1", "…", "9"]),
    ("wsFocus", &["Alt", "Mod", "←↑↓→"]),
    ("wsSwap", &["Alt", "Mod", "Shift", "←↑↓→"]),
    ("wsQuickOpen", &["Mod", "P"]),
    ("wsExplorer", &["Mod", "Shift", "E"]),
    ("wsSearch", &["Mod", "Shift", "F"]),
    ("wsTermSearch", &["Ctrl", "Alt", "F"]),
    ("wsFocusMode", &["Mod", "."]),
    ("wsProjects", &["Ctrl", "Alt", "P"]),
    ("wsPrompts", &["Mod", "Shift", "P"]),
    ("wsOutline", &["Mod", "F12"]),
    ("wsUsages", &["Shift", "F12"]),
    ("wsRecent", &["Mod", "E"]),
    ("wsBookmark", &["F11"]),
    ("wsNavBack", &["Ctrl", "-"]),
    ("wsNavForward", &["Ctrl", "Shift", "-"]),
    ("wsNotes", &["Ctrl", "Alt", "N"]),
    ("wsShareMode", &["Ctrl", "Alt", "H"]),
    ("wsGroupAdd", &["Ctrl", "Alt", "G"]),
    ("wsAccountNext", &["Alt", "Mod", "A"]),
    ("wsGroupFocus", &["Ctrl", "Alt", "←", "→"]),
    ("wsGroupMove", &["Ctrl", "Alt", "Shift", "←", "→"]),
    ("wsDropTerm", &["Ctrl", "`"]),
    ("wsFind", &["Mod", "F"]),
    ("wsNextChange", &["F7", "Shift", "F7"]),
    ("wsDiffFile", &["[", "]"]),
    ("wsJumpSource", &["F4"]),
    ("wsShowDiff", &["Alt", "Mod", "D"]),
];

const WIN: &[Row] = &[
    ("wsNew", &["Ctrl", "Shift", "T"]),
    ("wsSplit", &["Alt", "Shift", "D"]),
    ("wsSplitRight", &["Alt", "Shift", "+"]),
    ("wsSplitDown", &["Alt", "Shift", "-"]),
    ("wsClose", &["Ctrl", "Shift", "W"]),
    ("wsReopen", &["Ctrl", "Shift", "Z"]),
    ("wsZoom", &["Ctrl", "Shift", "Enter"]),
    ("wsAttention", &["Ctrl", "Shift", "A"]),
    ("wsAsked", &["Ctrl", "Alt", "Q"]),
    ("wsOldestWait", &["Ctrl", "Alt", "J"]),
    ("wsMru", &["Ctrl", "Tab"]),
    ("wsCycle", &["Ctrl", "PgUp", "PgDn"]),
    ("wsMoveTab", &["Ctrl", "Shift", "PgUp", "PgDn"]),
    ("wsTab", &["Ctrl", "Alt", "1", "…", "9"]),
    ("wsFocus", &["Alt", "←↑↓→"]),
    ("wsSwap", &["Alt", "Shift", "←↑↓→"]),
    ("wsQuickOpen", &["Ctrl", "Shift", "P"]),
    ("wsExplorer", &["Ctrl", "Shift", "E"]),
    ("wsSearch", &["Alt", "Shift", "F"]),
    ("wsTermSearch", &["Ctrl", "Alt", "F"]),
    ("wsFocusMode", &["Ctrl", "."]),
    ("wsProjects", &["Ctrl", "Alt", "P"]),
    ("wsPrompts", &["Alt", "Shift", "P"]),
    ("wsOutline", &["Ctrl", "F12"]),
    ("wsUsages", &["Shift", "F12"]),
    ("wsRecent", &["Alt", "Shift", "E"]),
    ("wsBookmark", &["F11"]),
    ("wsNavBack", &["Ctrl", "Alt", "←"]),
    ("wsNavForward", &["Ctrl", "Alt", "→"]),
    ("wsNotes", &["Ctrl", "Alt", "N"]),
    ("wsShareMode", &["Ctrl", "Alt", "H"]),
    ("wsGroupAdd", &["Ctrl", "Alt", "G"]),
    ("wsAccountNext", &["Ctrl", "Alt", "A"]),
    ("wsGroupFocus", &["Ctrl", "Alt", "←", "→"]),
    ("wsGroupMove", &["Ctrl", "Alt", "Shift", "←", "→"]),
    ("wsDropTerm", &["Ctrl", "`"]),
    ("wsFind", &["Ctrl", "Shift", "F"]),
    ("wsNextChange", &["F7", "Shift", "F7"]),
    ("wsDiffFile", &["[", "]"]),
    ("wsJumpSource", &["F4"]),
    ("wsShowDiff", &["Ctrl", "D"]),
];

pub fn default_workspace_rows(mac: bool) -> &'static [Row] {
    if mac {
        MAC
    } else {
        WIN
    }
}

pub fn default_workspace_shortcuts(mac: bool) -> Vec<ShortcutDef> {
    default_workspace_rows(mac).iter().map(|(id, keys)| def("workspace", id, keys)).collect()
}

pub const GLOBAL_DEFAULTS: &[Row] = &[("palette", &["Mod", "K"]), ("paletteTerm", &["Mod", "Shift", "K"]), ("settings", &["Mod", ","])];

pub fn global_default(id: &str) -> Option<&'static [&'static str]> {
    GLOBAL_DEFAULTS.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)
}

const SHORTCUTS: &[(&str, &[&str], &str)] = &[
    ("sessions", &["S"], "panels"),
    ("sessionsPin", &["Shift", "S"], "panels"),
    ("tabs", &["0", "…", "9"], "map"),
    ("fit", &["F"], "map"),
    ("monitorMode", &["Alt", "1", "/", "2"], "panels"),
    ("cmdPanel", &["`"], "panels"),
    ("esc", &["Esc"], "map"),
    ("mapNav", &["←↑↓→"], "map"),
    ("mapEnter", &["Enter"], "map"),
    ("mapFold", &["Space"], "map"),
    ("mapCopy", &["Mod", "C"], "map"),
    ("mapFind", &["Mod", "F"], "map"),
    ("mapMenu", &["Shift", "F10"], "map"),
    ("hints", &["H"], "help"),
    ("help", &["?"], "help"),
    ("palette", &["Mod", "K"], "help"),
    ("settings", &["Mod", ","], "help"),
];

pub fn app_shortcuts() -> Vec<ShortcutDef> {
    SHORTCUTS.iter().map(|(id, keys, group)| def(group, id, keys)).collect()
}

pub fn view_shortcuts(mac: bool) -> Vec<ShortcutDef> {
    let rows: [Row; 3] = if mac {
        [("zoomApp", &["Mod", "+", "−", "0"]), ("zoomCode", &["Alt", "Mod", "+", "−", "0"]), ("zoomWheel", &["Ctrl", "Scroll"])]
    } else {
        [("zoomApp", &["Ctrl", "+", "−", "0"]), ("zoomCode", &["Ctrl", "Alt", "+", "−", "0"]), ("zoomWheel", &["Ctrl", "Wheel"])]
    };
    rows.iter().map(|(id, keys)| def("view", id, keys)).collect()
}

pub fn detach_keys(mac: bool) -> &'static [&'static str] {
    if mac {
        &["Alt", "Mod", "T"]
    } else {
        &["Ctrl", "Alt", "T"]
    }
}

const MAC_ORDER: [&str; 4] = ["Ctrl", "Alt", "Shift", "Mod"];
const WIN_ORDER: [&str; 4] = ["Mod", "Ctrl", "Alt", "Shift"];

fn mac_symbol(k: &str) -> Option<&'static str> {
    Some(match k {
        "Ctrl" => "⌃",
        "Alt" => "⌥",
        "Shift" => "⇧",
        "Mod" => "⌘",
        "Enter" => "↩",
        "Backspace" => "⌫",
        _ => return None,
    })
}

pub fn format_keys<S: AsRef<str>>(keys: &[S], mac: bool) -> Vec<String> {
    let order: &[&str; 4] = if mac { &MAC_ORDER } else { &WIN_ORDER };
    let mut out = Vec::new();
    let mut mods: Vec<String> = Vec::new();
    let flush = |mods: &mut Vec<String>, out: &mut Vec<String>| {
        let mut names: Vec<String> = Vec::new();
        for k in mods.drain(..) {
            let n = if !mac && k == "Mod" { "Ctrl".to_string() } else { k };
            if !names.contains(&n) {
                names.push(n);
            }
        }
        names.sort_by_key(|n| order.iter().position(|o| o == n).map_or(-1, |p| p as i64));
        for m in names {
            out.push(if mac { mac_symbol(&m).map_or(m, str::to_string) } else { m });
        }
    };
    for k in keys {
        let k = k.as_ref();
        if order.contains(&k) {
            mods.push(k.to_string());
            continue;
        }
        flush(&mut mods, &mut out);
        out.push(if mac { mac_symbol(k).unwrap_or(k).to_string() } else { k.to_string() });
    }
    flush(&mut mods, &mut out);
    out
}

pub fn key_combo<S: AsRef<str>>(keys: &[S], mac: bool) -> String {
    format_keys(keys, mac).join(if mac { "" } else { "+" })
}
