use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::defaults::{default_workspace_rows, default_workspace_shortcuts, global_default, ShortcutDef, GLOBAL_DEFAULTS};
use super::keys::{chord_from_event, chord_id, is_fn_key, keys_id, parse_chord, KeyLike, MODIFIERS};

pub const STORE_KEY: &str = "ccm.shortcuts";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandAction {
    pub t: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<i8>,
}

pub const COMMANDS: &[(&str, &str, Option<&str>, Option<i8>)] = &[
    ("wsNew", "newTab", None, None),
    ("wsSplit", "split", None, None),
    ("wsSplitRight", "split", Some("row"), None),
    ("wsSplitDown", "split", Some("col"), None),
    ("wsClose", "closePane", None, None),
    ("wsReopen", "reopen", None, None),
    ("wsZoom", "zoom", None, None),
    ("wsAttention", "attention", None, None),
    ("wsAsked", "asked", None, None),
    ("wsOldestWait", "oldestWait", None, None),
    ("wsMru", "mru", None, Some(1)),
    ("wsQuickOpen", "quickOpen", None, None),
    ("wsExplorer", "explorer", None, None),
    ("wsSearch", "search", None, None),
    ("wsTermSearch", "termSearch", None, None),
    ("wsFocusMode", "focusMode", None, None),
    ("wsPrompts", "prompts", None, None),
    ("wsRecent", "recent", None, None),
    ("wsNotes", "notes", None, None),
    ("wsShareMode", "shareMode", None, None),
    ("wsDropTerm", "dropTerm", None, None),
    ("wsGroupAdd", "addGroup", None, None),
    ("wsAccountNext", "accountNext", None, None),
    ("wsNavBack", "navBack", None, None),
    ("wsNavForward", "navForward", None, None),
];

pub fn command(id: &str) -> Option<CommandAction> {
    COMMANDS.iter().find(|c| c.0 == id).map(|c| CommandAction { t: c.1.to_string(), dir: c.2.map(str::to_string), step: c.3 })
}

pub fn rebindable() -> Vec<&'static str> {
    COMMANDS.iter().map(|c| c.0).chain(std::iter::once("palette")).collect()
}

pub fn is_rebindable(id: &str) -> bool {
    id == "palette" || COMMANDS.iter().any(|c| c.0 == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ReservedReason {
    Incomplete,
    NoModifier,
    Terminal,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
}

impl SetResult {
    fn ok() -> SetResult {
        SetResult { ok: true, reason: None, with: None }
    }

    fn reserved(r: ReservedReason) -> SetResult {
        let reason = match r {
            ReservedReason::Incomplete => "incomplete",
            ReservedReason::NoModifier => "noModifier",
            ReservedReason::Terminal => "terminal",
            ReservedReason::System => "system",
        };
        SetResult { ok: false, reason: Some(reason), with: None }
    }
}

const NAMED_ONLY: [&str; 13] = ["Tab", "Enter", "Escape", "PageUp", "PageDown", "Home", "End", "Delete", "Backspace", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"];
const MAC_SYSTEM: [&str; 12] = ["KeyC", "KeyV", "KeyX", "KeyA", "KeyQ", "KeyH", "KeyM", "Tab", "Space", "Equal", "Minus", "Digit0"];

pub fn reserved_reason<S: AsRef<str>>(keys: &[S], mac: bool) -> Option<ReservedReason> {
    use ReservedReason::*;
    let Some(c) = parse_chord(keys, mac) else { return Some(Incomplete) };
    let has = |m: &str| c.mods.iter().any(|x| x == m);
    let (ctrl, alt, shift, md) = (has("Ctrl"), has("Alt"), has("Shift"), has("Mod"));
    let code = c.code.as_str();
    let n = c.mods.len();
    if n == 0 {
        return if is_fn_key(code) { None } else { Some(NoModifier) };
    }
    if !is_fn_key(code) && n == 1 && shift {
        return Some(NoModifier);
    }
    let named = NAMED_ONLY.contains(&code) || is_fn_key(code);
    if mac {
        if !named && n == 1 && (ctrl || alt) {
            return Some(Terminal);
        }
        if md && !alt && !ctrl && !shift && MAC_SYSTEM.contains(&code) {
            return Some(System);
        }
        if md && shift && !alt && !ctrl && code == "Equal" {
            return Some(System);
        }
        return None;
    }
    if !named && n == 1 && (ctrl || alt) {
        return Some(Terminal);
    }
    if ctrl && shift && !alt && (code == "KeyC" || code == "KeyV") {
        return Some(Terminal);
    }
    let sys = (alt && !ctrl && !shift && matches!(code, "Tab" | "F4" | "Escape"))
        || (ctrl && !alt && !shift && matches!(code, "Escape" | "Equal" | "Minus" | "Digit0"))
        || (ctrl && shift && !alt && matches!(code, "Escape" | "Equal"))
        || (ctrl && alt && code == "Delete");
    sys.then_some(System)
}

pub fn default_keys(id: &str, mac: bool) -> Vec<String> {
    if let Some(g) = global_default(id) {
        return g.iter().map(|k| k.to_string()).collect();
    }
    default_workspace_rows(mac).iter().find(|(k, _)| *k == id).map(|(_, v)| v.iter().map(|k| k.to_string()).collect()).unwrap_or_default()
}

fn single_chord_id(keys: &[String], mac: bool) -> Option<String> {
    if keys.iter().filter(|k| !MODIFIERS.contains(&k.as_str())).count() != 1 {
        return None;
    }
    keys_id(keys, mac)
}

fn with_shift<S: AsRef<str>>(keys: &[S]) -> Vec<String> {
    keys.iter().map(|k| k.as_ref().to_string()).chain(std::iter::once("Shift".to_string())).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bindings {
    overrides: Vec<(String, Vec<String>)>,
    dirty: bool,
}

impl Bindings {
    pub fn load(raw: Option<&str>) -> Bindings {
        let parsed: Option<Value> = serde_json::from_str(raw.unwrap_or("{}")).ok();
        let Some(Value::Object(map)) = parsed else { return Bindings::default() };
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        for (id, v) in map {
            let Some(arr) = v.as_array() else { continue };
            if !is_rebindable(&id) || !arr.iter().all(Value::is_string) {
                continue;
            }
            let keys: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
            if parse_chord(&keys, false).is_some() {
                out.push((id, keys));
            }
        }
        Bindings { overrides: out, dirty: false }
    }

    pub fn overrides(&self) -> &[(String, Vec<String>)] {
        &self.overrides
    }

    pub fn stored(&self) -> Option<String> {
        if self.overrides.is_empty() {
            return None;
        }
        let map: Map<String, Value> = self.overrides.iter().map(|(k, v)| (k.clone(), Value::from(v.clone()))).collect();
        Some(Value::Object(map).to_string())
    }

    fn get(&self, id: &str) -> Option<&Vec<String>> {
        self.overrides.iter().find(|(k, _)| k == id).map(|(_, v)| v)
    }

    pub fn effective_keys(&self, id: &str, mac: bool) -> Vec<String> {
        self.get(id).cloned().unwrap_or_else(|| default_keys(id, mac))
    }

    pub fn is_overridden(&self, id: &str) -> bool {
        self.get(id).is_some()
    }

    pub fn is_available(id: &str, mac: bool) -> bool {
        global_default(id).is_some() || !default_keys(id, mac).is_empty()
    }

    pub fn available_commands(mac: bool) -> Vec<&'static str> {
        rebindable().into_iter().filter(|id| Self::is_available(id, mac)).collect()
    }

    pub fn workspace_shortcuts(&self, mac: bool) -> Vec<ShortcutDef> {
        default_workspace_shortcuts(mac)
            .into_iter()
            .map(|mut s| {
                if self.is_overridden(&s.id) {
                    s.keys = self.effective_keys(&s.id, mac);
                }
                s
            })
            .collect()
    }

    pub fn find_conflict<S: AsRef<str>>(&self, id: &str, keys: &[S], mac: bool) -> Option<String> {
        let want = keys_id(keys, mac)?;
        let mut candidates: Vec<&str> = Vec::new();
        for c in default_workspace_rows(mac).iter().map(|r| r.0).chain(GLOBAL_DEFAULTS.iter().map(|r| r.0)) {
            if !candidates.contains(&c) {
                candidates.push(c);
            }
        }
        for other in candidates {
            if other == id {
                continue;
            }
            let eff = self.effective_keys(other, mac);
            if single_chord_id(&eff, mac).as_deref() == Some(want.as_str()) {
                return Some(other.to_string());
            }
            if other == "wsMru" && !eff.is_empty() && !eff.iter().any(|k| k == "Shift") && keys_id(&with_shift(&eff), mac).as_deref() == Some(want.as_str()) {
                return Some(other.to_string());
            }
        }
        None
    }

    pub fn conflict_for_mru<S: AsRef<str>>(&self, keys: &[S], mac: bool) -> Option<String> {
        if keys.iter().any(|k| k.as_ref() == "Shift") {
            return None;
        }
        let rev = keys_id(&with_shift(keys), mac)?;
        Self::available_commands(mac)
            .into_iter()
            .filter(|o| *o != "wsMru")
            .find(|o| single_chord_id(&self.effective_keys(o, mac), mac).as_deref() == Some(rev.as_str()))
            .map(str::to_string)
    }

    pub fn validate_binding<S: AsRef<str>>(&self, id: &str, keys: &[S], mac: bool) -> SetResult {
        if let Some(r) = reserved_reason(keys, mac) {
            return SetResult::reserved(r);
        }
        let clash = self.find_conflict(id, keys, mac).or_else(|| if id == "wsMru" { self.conflict_for_mru(keys, mac) } else { None });
        match clash {
            Some(with) => SetResult { ok: false, reason: Some("conflict"), with: Some(with) },
            None => SetResult::ok(),
        }
    }

    pub fn set_binding<S: AsRef<str>>(&mut self, id: &str, keys: &[S], mac: bool) -> SetResult {
        if !is_rebindable(id) {
            return SetResult::reserved(ReservedReason::Incomplete);
        }
        let res = self.validate_binding(id, keys, mac);
        if !res.ok {
            return res;
        }
        if keys_id(keys, mac) == keys_id(&default_keys(id, mac), mac) {
            self.reset_binding(id);
            return res;
        }
        let keys: Vec<String> = keys.iter().map(|k| k.as_ref().to_string()).collect();
        match self.overrides.iter_mut().find(|(k, _)| k == id) {
            Some(slot) => slot.1 = keys,
            None => self.overrides.push((id.to_string(), keys)),
        }
        self.dirty = true;
        res
    }

    pub fn reset_binding(&mut self, id: &str) {
        if self.is_overridden(id) {
            self.overrides.retain(|(k, _)| k != id);
            self.dirty = true;
        }
    }

    pub fn reset_all(&mut self) {
        self.overrides.clear();
        self.dirty = true;
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    pub fn is_rebound(&self, t: &str, dir: Option<&str>, mac: bool) -> bool {
        let Some(id) = command_of(t, dir) else { return false };
        let Some(keys) = self.get(&id) else { return false };
        keys_id(keys, mac) != keys_id(&default_keys(&id, mac), mac)
    }

    pub fn override_action(&self, e: &KeyLike, mac: bool) -> Option<CommandAction> {
        if self.overrides.is_empty() {
            return None;
        }
        let got = chord_id(&chord_from_event(e, mac)?);
        for (id, keys) in &self.overrides {
            let Some(action) = command(id) else { continue };
            if keys_id(keys, mac).as_deref() == Some(got.as_str()) {
                return Some(action);
            }
            if id == "wsMru" && !keys.iter().any(|k| k == "Shift") && keys_id(&with_shift(keys), mac).as_deref() == Some(got.as_str()) {
                return Some(CommandAction { t: "mru".into(), dir: None, step: Some(-1) });
            }
        }
        None
    }

    pub fn override_palette(&self, e: &KeyLike, mac: bool) -> Option<bool> {
        let keys = self.get("palette")?;
        Some(keys_id(keys, mac) == chord_from_event(e, mac).map(|c| chord_id(&c)))
    }
}

pub fn command_of(t: &str, dir: Option<&str>) -> Option<String> {
    if t == "mru" {
        return Some("wsMru".into());
    }
    COMMANDS.iter().find(|c| c.1 == t && c.2 == dir).map(|c| c.0.to_string())
}
