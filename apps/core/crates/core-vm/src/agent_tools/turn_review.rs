use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub label: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpLabel {
    pub kind: String,
    pub title: String,
    pub terminal_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnPair {
    pub before: Checkpoint,
    pub after: Checkpoint,
    pub title: String,
}

const KEEP: &[u8] = b"-_.!~*'()";

pub fn encode_uri_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || KEEP.contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn decode_uri_component(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn cp_label(kind: &str, terminal_id: &str, title: &str) -> String {
    format!("{kind}@{}:{title}", encode_uri_component(terminal_id))
}

fn labelled(label: &str) -> Option<CpLabel> {
    let kind = ["before", "after"].into_iter().find(|k| label.starts_with(k))?;
    let rest = &label[kind.len()..];
    if let Some(after_at) = rest.strip_prefix('@') {
        if let Some(i) = after_at.find(':') {
            let id = &after_at[..i];
            let terminal_id = if id.is_empty() { None } else { Some(decode_uri_component(id).unwrap_or_else(|| id.to_string())) };
            return Some(CpLabel { kind: kind.into(), title: after_at[i + 1..].to_string(), terminal_id });
        }
        return None;
    }
    let title = rest.strip_prefix(':')?;
    Some(CpLabel { kind: kind.into(), title: title.to_string(), terminal_id: None })
}

pub fn parse_cp_label(label: &str) -> CpLabel {
    if let Some(l) = labelled(label) {
        return l;
    }
    match label.find(':') {
        None => CpLabel { kind: label.to_string(), title: String::new(), terminal_id: None },
        Some(i) => CpLabel { kind: label[..i].to_string(), title: label[i + 1..].to_string(), terminal_id: None },
    }
}

pub fn turn_pair(list: &[Checkpoint], id: &str) -> Option<TurnPair> {
    let i = list.iter().position(|c| c.id == id)?;
    let cp = &list[i];
    let me = parse_cp_label(&cp.label);
    match me.kind.as_str() {
        "after" => {
            for c in &list[i + 1..] {
                match parse_cp_label(&c.label).kind.as_str() {
                    "before" => return Some(TurnPair { before: c.clone(), after: cp.clone(), title: me.title }),
                    "after" => return None,
                    _ => {}
                }
            }
        }
        "before" => {
            for c in list[..i].iter().rev() {
                let other = parse_cp_label(&c.label);
                match other.kind.as_str() {
                    "after" => {
                        let title = if other.title.is_empty() { me.title } else { other.title };
                        return Some(TurnPair { before: cp.clone(), after: c.clone(), title });
                    }
                    "before" => return None,
                    _ => {}
                }
            }
        }
        _ => {}
    }
    None
}

pub fn latest_turn_pair(list: &[Checkpoint], terminal_id: &str) -> Option<TurnPair> {
    let after = list.iter().find(|c| {
        let p = parse_cp_label(&c.label);
        p.kind == "after" && p.terminal_id.as_deref() == Some(terminal_id)
    })?;
    turn_pair(list, &after.id)
}
