use serde::{Deserialize, Serialize};

pub const MODIFIERS: [&str; 4] = ["Ctrl", "Alt", "Shift", "Mod"];

const NAMED: &[(&str, &str)] = &[
    ("Tab", "Tab"),
    ("Enter", "Enter"),
    ("Esc", "Escape"),
    ("Space", "Space"),
    ("PgUp", "PageUp"),
    ("PgDn", "PageDown"),
    ("Home", "Home"),
    ("End", "End"),
    ("Delete", "Delete"),
    ("Backspace", "Backspace"),
    ("`", "Backquote"),
    ("-", "Minus"),
    ("+", "Equal"),
    ("=", "Equal"),
    (".", "Period"),
    (",", "Comma"),
    ("/", "Slash"),
    (";", "Semicolon"),
    ("'", "Quote"),
    ("[", "BracketLeft"),
    ("]", "BracketRight"),
    ("\\", "Backslash"),
    ("←", "ArrowLeft"),
    ("→", "ArrowRight"),
    ("↑", "ArrowUp"),
    ("↓", "ArrowDown"),
];

const CODE_TOKEN: &[(&str, &str)] = &[
    ("Tab", "Tab"),
    ("Enter", "Enter"),
    ("Escape", "Esc"),
    ("Space", "Space"),
    ("PageUp", "PgUp"),
    ("PageDown", "PgDn"),
    ("Home", "Home"),
    ("End", "End"),
    ("Delete", "Delete"),
    ("Backspace", "Backspace"),
    ("Backquote", "`"),
    ("Minus", "-"),
    ("Equal", "+"),
    ("Period", "."),
    ("Comma", ","),
    ("Slash", "/"),
    ("Semicolon", ";"),
    ("Quote", "'"),
    ("BracketLeft", "["),
    ("BracketRight", "]"),
    ("Backslash", "\\"),
    ("ArrowLeft", "←"),
    ("ArrowRight", "→"),
    ("ArrowUp", "↑"),
    ("ArrowDown", "↓"),
];

pub fn is_modifier(k: &str) -> bool {
    MODIFIERS.contains(&k)
}

pub fn is_fn_key(s: &str) -> bool {
    match s.strip_prefix('F') {
        Some(n) => matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "10" | "11" | "12"),
        None => false,
    }
}

fn single(s: &str, pred: fn(char) -> bool) -> Option<char> {
    let mut it = s.chars();
    let c = it.next()?;
    (it.next().is_none() && pred(c)).then_some(c)
}

pub fn token_to_code(token: &str) -> Option<String> {
    if let Some(c) = single(token, |c| c.is_ascii_uppercase()) {
        return Some(format!("Key{c}"));
    }
    if let Some(c) = single(token, |c| c.is_ascii_digit()) {
        return Some(format!("Digit{c}"));
    }
    if is_fn_key(token) {
        return Some(token.to_string());
    }
    NAMED.iter().find(|(k, _)| *k == token).map(|(_, v)| v.to_string())
}

pub fn code_to_token(code: &str) -> Option<String> {
    if let Some(c) = code.strip_prefix("Key").and_then(|r| single(r, |c| c.is_ascii_uppercase())) {
        return Some(c.to_string());
    }
    if let Some(c) = code.strip_prefix("Digit").and_then(|r| single(r, |c| c.is_ascii_digit())) {
        return Some(c.to_string());
    }
    if is_fn_key(code) {
        return Some(code.to_string());
    }
    CODE_TOKEN.iter().find(|(k, _)| *k == code).map(|(_, v)| v.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    pub mods: Vec<String>,
    pub code: String,
}

pub fn parse_chord<S: AsRef<str>>(keys: &[S], mac: bool) -> Option<Chord> {
    let mut mods: Vec<&str> = Vec::new();
    let mut code: Option<String> = None;
    for k in keys {
        let k = k.as_ref();
        if is_modifier(k) {
            mods.push(if !mac && k == "Mod" { "Ctrl" } else { k });
        } else if code.is_none() {
            code = token_to_code(k);
        } else {
            return None;
        }
    }
    let code = code?;
    Some(Chord { mods: MODIFIERS.iter().filter(|m| mods.contains(m)).map(|m| m.to_string()).collect(), code })
}

pub fn chord_id(c: &Chord) -> String {
    format!("{}:{}", c.mods.join("+"), c.code)
}

pub fn keys_id<S: AsRef<str>>(keys: &[S], mac: bool) -> Option<String> {
    parse_chord(keys, mac).map(|c| chord_id(&c))
}

pub fn chord_keys(c: &Chord) -> Vec<String> {
    let mut out = c.mods.clone();
    out.push(code_to_token(&c.code).unwrap_or_else(|| c.code.clone()));
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyLike {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub ctrl_key: bool,
    #[serde(default)]
    pub alt_key: bool,
    #[serde(default)]
    pub shift_key: bool,
    #[serde(default)]
    pub meta_key: bool,
    #[serde(default, skip_serializing)]
    pub alt_graph: bool,
}

fn is_modifier_code(code: &str) -> bool {
    ["Control", "Alt", "Shift", "Meta", "OS"].iter().any(|p| code.strip_prefix(p).is_some_and(|r| r == "Left" || r == "Right"))
}

pub fn chord_from_event(e: &KeyLike, mac: bool) -> Option<Chord> {
    if is_modifier_code(&e.code) || e.code.is_empty() || e.alt_graph || (!mac && e.meta_key) {
        return None;
    }
    code_to_token(&e.code)?;
    let mut mods = Vec::new();
    if e.ctrl_key {
        mods.push("Ctrl".to_string());
    }
    if e.alt_key {
        mods.push("Alt".to_string());
    }
    if e.shift_key {
        mods.push("Shift".to_string());
    }
    if mac && e.meta_key {
        mods.push("Mod".to_string());
    }
    Some(Chord { mods, code: e.code.clone() })
}

pub fn event_chord_id(e: &KeyLike, mac: bool) -> Option<String> {
    chord_from_event(e, mac).map(|c| chord_id(&c))
}
