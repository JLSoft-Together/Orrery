use std::collections::HashSet;

use serde_json::{Map, Value};

use super::sync_merge::{KeyPath, Node, Op, Snapshot};
use super::{SyncDoc, SyncRules};

#[derive(Clone, Debug)]
pub(crate) struct JsonDoc {
    map: Map<String, Value>,
}

fn fp(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

impl SyncDoc for JsonDoc {
    fn parse(text: &str) -> Result<Self, String> {
        match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => Ok(JsonDoc { map }),
            Ok(_) => Err("not_object".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    fn empty() -> Self {
        JsonDoc { map: Map::new() }
    }

    fn has_duplicate_keys(text: &str, rules: &SyncRules) -> bool {
        has_duplicate_keys(text, &rules.nested_maps)
    }

    fn snapshot(&self, rules: &SyncRules) -> Snapshot {
        self.map
            .iter()
            .filter(|(k, _)| !rules.is_excluded(k))
            .map(|(k, v)| {
                let node = match v {
                    Value::Object(m) if rules.is_nested(k) => {
                        Node::Map(m.iter().map(|(sk, sv)| (sk.clone(), fp(sv))).collect())
                    }
                    _ => Node::Leaf(fp(v)),
                };
                (k.clone(), node)
            })
            .collect()
    }

    fn apply(&mut self, ops: &[Op], src: &Self) {
        for op in ops {
            match op {
                Op::Copy(KeyPath::Top(k)) => {
                    if let Some(v) = src.map.get(k) {
                        self.map.insert(k.clone(), v.clone());
                    }
                }
                Op::Remove(KeyPath::Top(k)) => {
                    self.map.shift_remove(k);
                }
                Op::Copy(KeyPath::Sub(k, sk)) => {
                    let Some(v) = src
                        .map
                        .get(k)
                        .and_then(Value::as_object)
                        .and_then(|m| m.get(sk))
                    else {
                        continue;
                    };
                    let slot = self
                        .map
                        .entry(k.clone())
                        .or_insert_with(|| Value::Object(Map::new()));
                    if !slot.is_object() {
                        *slot = Value::Object(Map::new());
                    }
                    if let Some(m) = slot.as_object_mut() {
                        m.insert(sk.clone(), v.clone());
                    }
                }
                Op::Remove(KeyPath::Sub(k, sk)) => {
                    if let Some(m) = self.map.get_mut(k).and_then(Value::as_object_mut) {
                        m.shift_remove(sk);
                    }
                }
            }
        }
    }

    fn strip_excluded(&mut self, rules: &SyncRules) {
        self.map.retain(|k, _| !rules.is_excluded(k));
    }

    fn render(&self, indent: &str) -> String {
        let pretty = serde_json::to_string_pretty(&self.map).unwrap_or_default();
        if indent == "  " {
            return pretty;
        }
        pretty
            .split('\n')
            .map(|line| {
                let body = line.trim_start_matches(' ');
                let depth = (line.len() - body.len()) / 2;
                format!("{}{body}", indent.repeat(depth))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

struct Frame {
    obj: bool,
    track: bool,
    keys: HashSet<String>,
    last_key: Option<String>,
}

fn read_string(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

pub(crate) fn has_duplicate_keys(text: &str, nested: &[String]) -> bool {
    let bytes = text.as_bytes();
    let mut stack: Vec<Frame> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'[' => {
                let obj = bytes[i] == b'{';
                let track = obj
                    && match stack.len() {
                        0 => true,
                        1 => stack[0]
                            .last_key
                            .as_deref()
                            .is_some_and(|k| nested.iter().any(|n| n == k)),
                        _ => false,
                    };
                stack.push(Frame {
                    obj,
                    track,
                    keys: HashSet::new(),
                    last_key: None,
                });
                i += 1;
            }
            b'}' | b']' => {
                stack.pop();
                i += 1;
            }
            b'"' => {
                let end = read_string(bytes, i);
                let mut j = end;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b':' {
                    if let Some(frame) = stack.last_mut().filter(|f| f.obj) {
                        let raw = &text[i..end];
                        let key =
                            serde_json::from_str::<String>(raw).unwrap_or_else(|_| raw.to_string());
                        if frame.track && !frame.keys.insert(key.clone()) {
                            return true;
                        }
                        frame.last_key = Some(key);
                    }
                }
                i = end;
            }
            _ => i += 1,
        }
    }
    false
}
