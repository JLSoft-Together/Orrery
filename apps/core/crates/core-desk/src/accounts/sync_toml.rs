use toml_edit::{DocumentMut, Item, Table, TableLike, Value};

use super::sync_merge::{KeyPath, Node, Op, Snapshot};
use super::{SyncDoc, SyncRules};

#[derive(Clone, Debug)]
pub(crate) struct TomlDoc {
    doc: DocumentMut,
}

fn canon_table(t: &dyn TableLike) -> String {
    let mut parts: Vec<String> = t
        .iter()
        .map(|(k, v)| format!("{k:?}={}", canon_item(v)))
        .collect();
    parts.sort();
    format!("{{{}}}", parts.join(","))
}

fn canon_value(v: &Value) -> String {
    match v {
        Value::String(s) => format!("s{:?}", s.value()),
        Value::Integer(i) => format!("i{}", i.value()),
        Value::Float(f) => format!("f{:?}", f.value()),
        Value::Boolean(b) => format!("b{}", b.value()),
        Value::Datetime(d) => format!("d{}", d.value()),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(canon_value).collect::<Vec<_>>().join(",")
        ),
        Value::InlineTable(t) => canon_table(t),
    }
}

fn canon_item(item: &Item) -> String {
    match item {
        Item::None => "n".into(),
        Item::Value(v) => canon_value(v),
        Item::Table(t) => canon_table(t),
        Item::ArrayOfTables(a) => format!(
            "[{}]",
            a.iter()
                .map(|t| canon_table(t))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

fn implicit_table() -> Item {
    let mut t = Table::new();
    t.set_implicit(true);
    Item::Table(t)
}

impl SyncDoc for TomlDoc {
    fn parse(text: &str) -> Result<Self, String> {
        text.parse::<DocumentMut>()
            .map(|doc| TomlDoc { doc })
            .map_err(|e| e.to_string())
    }

    fn empty() -> Self {
        TomlDoc {
            doc: DocumentMut::new(),
        }
    }

    fn snapshot(&self, rules: &SyncRules) -> Snapshot {
        self.doc
            .as_table()
            .iter()
            .filter(|(k, _)| !rules.is_excluded(k))
            .map(|(k, item)| {
                let node = match item.as_table_like() {
                    Some(t) if rules.is_nested(k) => Node::Map(
                        t.iter()
                            .map(|(sk, sv)| (sk.to_string(), canon_item(sv)))
                            .collect(),
                    ),
                    _ => Node::Leaf(canon_item(item)),
                };
                (k.to_string(), node)
            })
            .collect()
    }

    fn apply(&mut self, ops: &[Op], src: &Self, _rules: &SyncRules) {
        for op in ops {
            match op {
                Op::Copy(KeyPath::Top(k)) => {
                    if let Some(item) = src.doc.get(k) {
                        self.doc.insert(k, item.clone());
                    }
                }
                Op::Remove(KeyPath::Top(k)) => {
                    self.doc.remove(k);
                }
                Op::Copy(KeyPath::Sub(k, sk)) => {
                    let Some(item) = src
                        .doc
                        .get(k)
                        .and_then(Item::as_table_like)
                        .and_then(|t| t.get(sk))
                    else {
                        continue;
                    };
                    if self.doc.get(k).and_then(Item::as_table_like).is_none() {
                        self.doc.insert(k, implicit_table());
                    }
                    if let Some(t) = self.doc.get_mut(k).and_then(Item::as_table_like_mut) {
                        t.insert(sk, item.clone());
                    }
                }
                Op::Remove(KeyPath::Sub(k, sk)) => {
                    if let Some(t) = self.doc.get_mut(k).and_then(Item::as_table_like_mut) {
                        t.remove(sk);
                    }
                }
            }
        }
    }

    fn strip_excluded(&mut self, rules: &SyncRules) {
        self.doc.as_table_mut().retain(|k, _| !rules.is_excluded(k));
    }

    fn render(&self, _indent: &str) -> String {
        self.doc.to_string()
    }
}
