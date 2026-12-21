use serde_json::{json, Map, Value};

use super::chat::{ChatMsg, PollRow};

pub const GUEST_COMMANDS: [&str; 5] = ["hello", "ws.get", "chat.page", "chat.watch", "chat.unwatch"];
pub const PANE_FIELDS: [&str; 9] = ["key", "kind", "preset", "agent", "state", "rail", "attention", "subagents", "busy"];
pub const TITLE_MAX: usize = 120;
pub const WAIT_MAX: usize = 200;
pub const TAB_MAX: usize = 120;

pub fn guest_allows(t: &str) -> bool {
    GUEST_COMMANDS.contains(&t)
}

fn path_char(c: char) -> bool {
    !c.is_whitespace() && !matches!(c, '"' | '\'' | '`' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | ',' | ';' | '|')
}

fn boundary(prev: Option<char>) -> bool {
    prev.is_none_or(|p| !(p.is_alphanumeric() || matches!(p, '/' | '\\' | '.' | '-' | '_' | '~' | '%' | '+')))
}

fn has_sep(token: &[char]) -> bool {
    token.iter().any(|c| matches!(c, '/' | '\\'))
}

fn path_end(chars: &[char], start: usize) -> usize {
    let mut j = start;
    while j < chars.len() && path_char(chars[j]) {
        j += 1;
    }
    while j + 1 < chars.len() && chars[j] == ' ' && path_char(chars[j + 1]) {
        let mut k = j + 1;
        while k < chars.len() && path_char(chars[k]) {
            k += 1;
        }
        if !has_sep(&chars[j + 1..k]) || starts_path(&chars[j + 1..k]) {
            break;
        }
        j = k;
    }
    j
}

fn starts_path(rest: &[char]) -> bool {
    match rest {
        ['/', '/', '/', c, ..] => c.is_alphanumeric(),
        ['/', c, ..] => c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '~'),
        ['~', '/' | '\\', ..] => true,
        ['\\', '\\', c, ..] => c.is_alphanumeric(),
        [d, ':', s, ..] => d.is_ascii_alphabetic() && matches!(s, '\\' | '/'),
        _ => false,
    }
}

fn last_part(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['/', '\\', '.', ':']);
    trimmed.rsplit(['/', '\\']).next().unwrap_or("")
}

pub fn scrub_paths(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if boundary(if i == 0 { None } else { Some(chars[i - 1]) }) && starts_path(&chars[i..]) {
            let j = path_end(&chars, i);
            let path: String = chars[i..j].iter().collect();
            let seps = path.chars().filter(|c| *c == '/' || *c == '\\').count();
            if seps >= 2 || path.starts_with('~') || path.chars().nth(1) == Some(':') {
                out.push('…');
                let tail = last_part(&path);
                if !tail.is_empty() {
                    out.push('/');
                    out.push_str(tail);
                }
            } else {
                out.push_str(&path);
            }
            i = j;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn safe_line(text: &str, max: usize) -> String {
    let masked = super::push_content::clean(text, &super::push_content::mask_text, usize::MAX);
    super::push_content::cut(&scrub_paths(&masked), max)
}

fn guest_pane(p: &Value) -> Value {
    let mut out = Map::new();
    for field in PANE_FIELDS {
        if let Some(v) = p.get(field).filter(|v| !v.is_null()) {
            out.insert(field.into(), v.clone());
        }
    }
    out.insert("title".into(), Value::from(safe_line(p["title"].as_str().unwrap_or(""), TITLE_MAX)));
    if let Some(w) = p["waitText"].as_str().map(|w| safe_line(w, WAIT_MAX)).filter(|w| !w.is_empty()) {
        out.insert("waitText".into(), Value::from(w));
    }
    Value::Object(out)
}

pub fn guest_snapshot(summary: &Value, panes: &[String], exp: u64) -> Value {
    let tabs: Vec<Value> = summary["tabs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tab| {
            let kept: Vec<Value> = tab["panes"].as_array().into_iter().flatten().filter(|p| p["key"].as_str().is_some_and(|k| panes.iter().any(|s| s == k))).map(guest_pane).collect();
            if kept.is_empty() {
                return None;
            }
            let name = safe_line(tab["name"].as_str().unwrap_or(""), TAB_MAX);
            Some(json!({ "key": tab["key"], "name": name, "panes": kept }))
        })
        .collect();
    json!({ "t": "ws.snapshot", "guest": true, "rev": summary["rev"].as_u64().unwrap_or(0), "exp": exp, "tabs": tabs })
}

fn scrub_field(v: &mut Value, field: &str) {
    if let Some(s) = v.get(field).and_then(Value::as_str) {
        let clean = scrub_paths(s);
        v[field] = Value::from(clean);
    }
}

pub fn plan_counts(item: &mut Value) {
    if item["k"] == "plan" {
        if let Some(obj) = item.as_object_mut() {
            obj.remove("items");
            obj.remove("recap");
        }
    }
}

pub fn scrub_item(item: &mut Value) {
    plan_counts(item);
    if let Some(obj) = item.as_object_mut() {
        obj.remove("root");
    }
    scrub_field(item, "text");
    if let Some(list) = item.get_mut("items").and_then(Value::as_array_mut) {
        for t in list {
            scrub_field(t, "target");
        }
    }
    if let Some(list) = item.get_mut("files").and_then(Value::as_array_mut) {
        for f in list {
            if let Some(p) = f.get("path").and_then(Value::as_str) {
                let short = last_part(p).to_owned();
                f["path"] = Value::from(short);
            }
        }
    }
}

pub fn scrub_items(items: &mut [Value]) {
    for item in items {
        scrub_item(item);
    }
}

pub fn scrub_chat(msg: ChatMsg) -> ChatMsg {
    map_chat(msg, scrub_items, true)
}

pub fn gate_chat(msg: ChatMsg, guest: bool, view: bool) -> ChatMsg {
    if guest {
        scrub_chat(msg)
    } else if view {
        view_chat(msg)
    } else {
        msg
    }
}

pub fn view_chat(msg: ChatMsg) -> ChatMsg {
    map_chat(msg, |items| items.iter_mut().for_each(plan_counts), false)
}

fn map_chat(msg: ChatMsg, f: fn(&mut [Value]), guest: bool) -> ChatMsg {
    match msg {
        ChatMsg::Reply { id, result, watch } => ChatMsg::Reply {
            id,
            result: result.map(|mut v| {
                if let Some(list) = v.get_mut("items").and_then(Value::as_array_mut) {
                    f(list);
                }
                v
            }),
            watch,
        },
        ChatMsg::Polled { rows } => ChatMsg::Polled {
            rows: rows
                .into_iter()
                .map(|row| match row {
                    PollRow::Items { pane, gen, mut items } => {
                        f(&mut items);
                        PollRow::Items { pane, gen, items }
                    }
                    other => other,
                })
                .collect(),
        },
        ChatMsg::Last { full, rows } => ChatMsg::Last { full, rows: if guest { Vec::new() } else { rows } },
    }
}
