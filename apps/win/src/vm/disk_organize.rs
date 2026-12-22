use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const MODES: [&str; 2] = ["type", "month"];
pub const KINDS: [&str; 8] = ["image", "video", "audio", "doc", "archive", "installer", "code", "other"];
pub const RULE_KINDS: [&str; 3] = ["ext", "name", "size"];
pub const MAX_RULES: usize = 30;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub path: String,
    pub label: String,
    pub ok: bool,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    pub kind: String,
    pub value: String,
    pub folder: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub id: String,
    pub at: f64,
    pub source: String,
    pub moved: f64,
    pub bytes: f64,
    pub undone: bool,
    pub auto: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub sources: Vec<Source>,
    pub source: String,
    pub mode: String,
    pub kinds: Vec<String>,
    pub rules: Vec<Rule>,
    pub auto: bool,
    pub runs: Vec<Run>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub target: String,
    pub size: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub id: String,
    pub source: String,
    pub items: Vec<Item>,
    pub skipped: usize,
    pub error: Option<String>,
}

impl Plan {
    pub fn kept(&self, excluded: &BTreeSet<String>) -> (usize, f64) {
        self.items.iter().filter(|i| !excluded.contains(&i.id)).fold((0, 0.0), |(n, b), i| (n + 1, b + i.size))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JunkItem {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub state: String,
    pub target: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Junk {
    pub indexed: bool,
    pub truncated: bool,
    pub items: Vec<JunkItem>,
}

impl Junk {
    pub fn preselect(&self) -> BTreeSet<String> {
        self.items.iter().filter(|i| i.state != "unknown").map(|i| i.path.clone()).collect()
    }
}

fn owned(v: &Value, key: &str) -> String {
    str_of(v, key).unwrap_or("").to_owned()
}

pub fn parse_state(v: &Value) -> Option<State> {
    let v = v.get("state").unwrap_or(v);
    let s = v.get("settings")?;
    Some(State {
        sources: list_of(v, "sources").iter().filter_map(|x| Some(Source { path: str_of(x, "path")?.to_owned(), label: owned(x, "label"), ok: bool_of(x, "ok"), reason: str_of(x, "reason").map(str::to_owned) })).collect(),
        source: owned(s, "source"),
        mode: str_of(s, "mode").unwrap_or("type").to_owned(),
        kinds: list_of(s, "kinds").iter().filter_map(|k| k.as_str().map(str::to_owned)).collect(),
        rules: list_of(s, "rules").iter().map(|r| Rule { kind: owned(r, "kind"), value: owned(r, "value"), folder: owned(r, "folder") }).collect(),
        auto: bool_of(s, "auto"),
        runs: list_of(v, "runs")
            .iter()
            .filter_map(|r| Some(Run { id: str_of(r, "id")?.to_owned(), at: num_of(r, "at").unwrap_or(0.0), source: owned(r, "source"), moved: num_of(r, "moved").unwrap_or(0.0), bytes: num_of(r, "bytes").unwrap_or(0.0), undone: bool_of(r, "undone"), auto: bool_of(r, "auto") }))
            .collect(),
    })
}

pub fn parse_plan(v: &Value) -> Plan {
    Plan {
        id: owned(v, "id"),
        source: owned(v, "source"),
        items: list_of(v, "items").iter().filter_map(|i| Some(Item { id: str_of(i, "id")?.to_owned(), name: owned(i, "name"), folder: owned(i, "folder"), target: owned(i, "target"), size: num_of(i, "size").unwrap_or(0.0) })).collect(),
        skipped: list_of(v, "skipped").len(),
        error: str_of(v, "error").map(str::to_owned),
    }
}

pub fn parse_junk(v: &Value) -> Junk {
    Junk {
        indexed: bool_of(v, "indexed"),
        truncated: bool_of(v, "truncated"),
        items: list_of(v, "items").iter().filter_map(|i| Some(JunkItem { path: str_of(i, "path")?.to_owned(), name: owned(i, "name"), kind: owned(i, "kind"), state: owned(i, "state"), target: str_of(i, "target").map(str::to_owned) })).collect(),
    }
}

pub fn next_of(list: &[&'static str], cur: &str) -> &'static str {
    let i = list.iter().position(|m| *m == cur).map_or(0, |i| i + 1);
    list[i % list.len()]
}

pub fn toggle_kind(kinds: &[String], kind: &str) -> Vec<String> {
    KINDS.iter().filter(|k| kinds.iter().any(|x| x == *k) != (**k == kind)).map(|k| (*k).to_owned()).collect()
}

fn reserved(s: &str) -> bool {
    let lower = s.to_lowercase();
    let stem = lower.split('.').next().unwrap_or("");
    matches!(stem, "con" | "prn" | "aux" | "nul") || ((stem.starts_with("com") || stem.starts_with("lpt")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit())
}

pub fn rule_valid(r: &Rule) -> bool {
    let folder = r.folder.trim();
    let bad = folder.chars().any(|c| "<>:\"/\\|?*".contains(c) || (c as u32) < 0x20);
    if folder.is_empty() || folder.encode_utf16().count() > 64 || bad || folder.ends_with('.') || reserved(folder) {
        return false;
    }
    let value = r.value.trim();
    match r.kind.as_str() {
        "ext" => {
            let e = value.strip_prefix('*').unwrap_or(value);
            let e = e.strip_prefix('.').unwrap_or(e);
            (1..=16).contains(&e.len()) && e.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'!' | b'-'))
        }
        "name" => !value.is_empty() && value.encode_utf16().count() <= 64,
        "size" => value.parse::<f64>().is_ok_and(|mb| mb.is_finite() && mb > 0.0 && mb <= 10_000_000.0),
        _ => false,
    }
}

pub fn rules_patch(rules: &[Rule]) -> Value {
    json!({ "rules": rules.iter().map(|r| json!({ "kind": r.kind, "value": r.value.trim(), "folder": r.folder.trim() })).collect::<Vec<_>>() })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ticket {
    Run { plan: String, excluded: BTreeSet<String> },
    Undo { run: String },
    Auto { sources: Vec<String>, mode: String, kinds: Vec<String>, rules: Vec<Rule> },
}

impl Ticket {
    pub fn auto(s: &State) -> Ticket {
        Ticket::Auto { sources: s.sources.iter().map(|x| x.path.clone()).collect(), mode: s.mode.clone(), kinds: s.kinds.clone(), rules: s.rules.clone() }
    }

    pub fn holds(&self, state: Option<&State>, plan: Option<&Plan>, excluded: &BTreeSet<String>) -> bool {
        match self {
            Ticket::Run { plan: id, excluded: before } => plan.is_some_and(|p| &p.id == id) && before == excluded,
            Ticket::Undo { run } => state.is_some_and(|s| s.runs.iter().any(|r| &r.id == run && !r.undone)),
            Ticket::Auto { .. } => state.is_some_and(|s| !s.auto && Ticket::auto(s) == *self),
        }
    }
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "unknown" => "disk.organize.err.unknown",
        "expired" => "disk.organize.err.expired",
        "empty" => "disk.organize.err.empty",
        "changed" => "disk.organize.err.changed",
        "missing" => "disk.organize.err.missing",
        "unreadable" => "disk.organize.err.unreadable",
        "protected" => "disk.organize.err.protected",
        "root" => "disk.organize.err.root",
        "system" => "disk.organize.err.system",
        "link" => "disk.organize.err.link",
        "notdir" => "disk.organize.err.notdir",
        "limit" => "disk.organize.err.limit",
        "done" => "disk.organize.err.done",
        _ => "disk.organize.err.other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> Value {
        json!({
            "settings": { "source": "/dl", "mode": "month", "auto": false, "kinds": ["image"], "rules": [{ "kind": "ext", "value": "pdf", "folder": "Docs" }] },
            "sources": [{ "path": "/dl", "label": "downloads", "ok": true }, { "path": "/x", "label": "custom", "ok": false, "reason": "missing" }],
            "runs": [{ "id": "r1", "at": 1.0, "source": "/dl", "moved": 3, "bytes": 30, "undone": false }]
        })
    }

    #[test]
    fn state_parses_bare_and_wrapped() {
        let s = parse_state(&state()).unwrap();
        assert_eq!((s.source.as_str(), s.mode.as_str(), s.sources.len(), s.runs.len(), s.rules.len()), ("/dl", "month", 2, 1, 1));
        assert_eq!(parse_state(&json!({ "state": state(), "reason": "limit" })), Some(s));
        assert_eq!(parse_state(&json!({ "error": "x" })), None);
    }

    #[test]
    fn kinds_modes_and_rules() {
        assert_eq!(next_of(&MODES, "type"), "month");
        assert_eq!(next_of(&MODES, "month"), "type");
        assert_eq!(next_of(&RULE_KINDS, "size"), "ext");
        assert_eq!(toggle_kind(&["image".into()], "doc"), ["image", "doc"]);
        assert_eq!(toggle_kind(&["image".into()], "image"), Vec::<String>::new());
        let rule = |kind: &str, value: &str, folder: &str| Rule { kind: kind.into(), value: value.into(), folder: folder.into() };
        for ok in [rule("ext", "*.PDF", "Docs"), rule("name", "invoice", "Bills"), rule("size", "0.5", "Big")] {
            assert!(rule_valid(&ok), "{ok:?}");
        }
        for bad in [rule("ext", "", "Docs"), rule("ext", "a b", "Docs"), rule("size", "0", "Big"), rule("size", "x", "Big"), rule("name", "a", ".."), rule("name", "a", "a/b"), rule("name", "a", "con"), rule("name", "a", ""), rule("other", "a", "F")] {
            assert!(!rule_valid(&bad), "{bad:?}");
        }
        assert_eq!(rules_patch(&[rule("ext", " pdf ", " Docs ")]), json!({ "rules": [{ "kind": "ext", "value": "pdf", "folder": "Docs" }] }));
    }

    #[test]
    fn tickets_die_when_the_data_behind_them_moves() {
        let s = parse_state(&state()).unwrap();
        let plan = parse_plan(&json!({ "id": "p1", "source": "/dl", "items": [{ "id": "0", "name": "a", "size": 2 }, { "id": "1", "name": "b", "size": 3 }] }));
        let none = BTreeSet::new();
        let one: BTreeSet<String> = ["1".to_owned()].into();
        assert_eq!((plan.kept(&none), plan.kept(&one)), ((2, 5.0), (1, 2.0)));
        let run = Ticket::Run { plan: "p1".into(), excluded: none.clone() };
        assert!(run.holds(Some(&s), Some(&plan), &none));
        assert!(!run.holds(Some(&s), Some(&plan), &one));
        assert!(!run.holds(Some(&s), Some(&Plan { id: "p2".into(), ..plan.clone() }), &none));
        assert!(!run.holds(Some(&s), None, &none));
        let undo = Ticket::Undo { run: "r1".into() };
        assert!(undo.holds(Some(&s), None, &none));
        let mut done = s.clone();
        done.runs[0].undone = true;
        assert!(!undo.holds(Some(&done), None, &none));
        let auto = Ticket::auto(&s);
        assert!(auto.holds(Some(&s), None, &none));
        assert!(!auto.holds(Some(&State { mode: "type".into(), ..s.clone() }), None, &none));
        assert!(!auto.holds(Some(&State { auto: true, ..s }), None, &none));
    }

    #[test]
    fn junk_keeps_unchecked_what_cannot_be_checked() {
        let j = parse_junk(&json!({ "indexed": true, "truncated": true, "items": [{ "path": "/a", "name": "a", "kind": "empty", "state": "empty" }, { "path": "/b", "name": "b", "kind": "shortcut", "state": "unknown", "target": "/n" }] }));
        assert!(j.indexed && j.truncated);
        assert_eq!(j.preselect().into_iter().collect::<Vec<_>>(), ["/a"]);
        assert!(!parse_junk(&json!({ "indexed": false, "items": [] })).indexed);
    }
}
