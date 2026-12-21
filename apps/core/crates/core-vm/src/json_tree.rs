use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::{cut_utf16, js_num, js_trim};

pub const CHILD_PAGE: usize = 200;
pub const ROW_LIMIT: usize = 3000;
const MATCH_VISIT_LIMIT: usize = 200_000;
const PREVIEW_MAX: usize = 160;
const SAFE_INT: u64 = (1 << 53) - 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Segment {
    Idx(usize),
    Key(String),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TreeRow {
    pub path: String,
    pub depth: usize,
    pub key: Option<Segment>,
    pub kind: String,
    pub preview: String,
    pub size: usize,
    pub expanded: bool,
    pub hit: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FlattenOptions {
    pub expanded: BTreeSet<String>,
    pub filter: Option<String>,
    pub shown: BTreeMap<String, usize>,
    pub limit: Option<usize>,
}

fn is_ident(s: &str) -> bool {
    let mut it = s.chars();
    matches!(it.next(), Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$') && it.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn quote(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

fn child_path(parent: &str, key: &Segment) -> String {
    match key {
        Segment::Idx(i) => format!("{parent}[{i}]"),
        Segment::Key(k) if is_ident(k) => {
            if parent.is_empty() {
                k.clone()
            } else {
                format!("{parent}.{k}")
            }
        }
        Segment::Key(k) => format!("{parent}[{}]", quote(k)),
    }
}

pub fn path_of(segments: &[Segment]) -> String {
    segments.iter().fold(String::new(), |acc, s| child_path(&acc, s))
}

pub fn kind_of(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::Number(_) => "number",
        Value::Bool(_) => "boolean",
        Value::String(_) => "string",
    }
}

fn entries_of(v: &Value) -> Vec<(Segment, &Value)> {
    match v {
        Value::Array(a) => a.iter().enumerate().map(|(i, x)| (Segment::Idx(i), x)).collect(),
        Value::Object(o) => o.iter().map(|(k, x)| (Segment::Key(k.clone()), x)).collect(),
        _ => Vec::new(),
    }
}

fn size_of(v: &Value) -> usize {
    match v {
        Value::Array(a) => a.len(),
        Value::Object(o) => o.len(),
        _ => 0,
    }
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn exact_int(n: &serde_json::Number) -> bool {
    let size = n.as_u64().or_else(|| n.as_i64().map(i64::unsigned_abs));
    size.is_some_and(|v| v > SAFE_INT)
}

pub fn preview_of(v: &Value) -> String {
    match v {
        Value::Object(_) => format!("{{{}}}", size_of(v)),
        Value::Array(_) => format!("[{}]", size_of(v)),
        Value::Null => "null".to_string(),
        Value::String(s) => {
            let long = utf16_len(s) > PREVIEW_MAX;
            let q = quote(if long { cut_utf16(s, PREVIEW_MAX) } else { s });
            if long {
                format!("{}…\"", &q[..q.len() - 1])
            } else {
                q
            }
        }
        Value::Number(n) if exact_int(n) => n.to_string(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), js_num),
        Value::Bool(b) => b.to_string(),
    }
}

struct Matches {
    hits: BTreeSet<String>,
    open: BTreeSet<String>,
}

fn walk_match(v: &Value, path: &str, ancestors: &[String], filter: &str, visits: &mut usize, m: &mut Matches) {
    for (key, child) in entries_of(v) {
        *visits += 1;
        if *visits > MATCH_VISIT_LIMIT {
            return;
        }
        let p = child_path(path, &key);
        if let Segment::Key(k) = &key {
            if k.to_lowercase().contains(filter) {
                m.hits.insert(p.clone());
                for a in ancestors {
                    m.open.insert(a.clone());
                }
                m.open.insert(path.to_string());
            }
        }
        if size_of(child) > 0 {
            let mut next = ancestors.to_vec();
            next.push(path.to_string());
            walk_match(child, &p, &next, filter, visits, m);
        }
    }
}

struct Flat<'a> {
    opts: &'a FlattenOptions,
    limit: usize,
    matches: Option<Matches>,
    rows: Vec<TreeRow>,
    truncated: bool,
}

impl Flat<'_> {
    fn is_open(&self, path: &str) -> bool {
        match &self.matches {
            Some(m) => m.open.contains(path) || self.opts.expanded.contains(path),
            None => self.opts.expanded.contains(path),
        }
    }

    fn visit(&mut self, v: &Value, path: &str, key: Option<Segment>, depth: usize) {
        if self.rows.len() >= self.limit {
            self.truncated = true;
            return;
        }
        let size = size_of(v);
        let expanded = size > 0 && self.is_open(path);
        let hit = self.matches.as_ref().is_some_and(|m| m.hits.contains(path));
        self.rows.push(TreeRow { path: path.to_string(), depth, key, kind: kind_of(v).to_string(), preview: preview_of(v), size, expanded, hit });
        if !expanded {
            return;
        }
        let all = entries_of(v);
        let only_hits = self.matches.as_ref().is_some_and(|m| !self.opts.expanded.contains(path) && !m.hits.contains(path));
        let kids: Vec<(Segment, &Value)> = if only_hits {
            let m = self.matches.as_ref();
            all.into_iter()
                .filter(|(k, _)| {
                    let p = child_path(path, k);
                    m.is_some_and(|m| m.hits.contains(&p) || m.open.contains(&p))
                })
                .collect()
        } else {
            all
        };
        let cap = self.opts.shown.get(path).copied().unwrap_or(CHILD_PAGE);
        let total = kids.len();
        for (k, child) in kids.into_iter().take(cap) {
            let p = child_path(path, &k);
            self.visit(child, &p, Some(k), depth + 1);
            if self.truncated {
                return;
            }
        }
        if total > cap {
            self.rows.push(TreeRow { path: format!("{path}#more"), depth: depth + 1, key: None, kind: "more".to_string(), preview: String::new(), size: total - cap, expanded: false, hit: false });
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Flattened {
    pub rows: Vec<TreeRow>,
    pub truncated: bool,
}

pub fn flatten_tree(root: &Value, opts: &FlattenOptions) -> Flattened {
    let limit = opts.limit.unwrap_or(ROW_LIMIT);
    let filter = js_trim(opts.filter.as_deref().unwrap_or("")).to_lowercase();
    let matches = if filter.is_empty() {
        None
    } else {
        let mut m = Matches { hits: BTreeSet::new(), open: BTreeSet::new() };
        let mut visits = 0;
        walk_match(root, "", &[], &filter, &mut visits, &mut m);
        Some(m)
    };
    let mut flat = Flat { opts, limit, matches, rows: Vec::new(), truncated: false };
    flat.visit(root, "", None, 0);
    Flattened { rows: flat.rows, truncated: flat.truncated }
}

fn walk_depth(v: &Value, path: &str, d: usize, depth: usize, max: usize, out: &mut BTreeSet<String>) {
    if d > depth || out.len() >= max || size_of(v) == 0 {
        return;
    }
    out.insert(path.to_string());
    for (k, child) in entries_of(v) {
        walk_depth(child, &child_path(path, &k), d + 1, depth, max, out);
    }
}

pub fn paths_to_depth(root: &Value, depth: usize, max: Option<usize>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    walk_depth(root, "", 0, depth, max.unwrap_or(2000), &mut out);
    out
}

pub fn tree_format(path: &str) -> Option<&'static str> {
    let p = path.to_lowercase();
    if p.ends_with(".json") {
        Some("json")
    } else if p.ends_with(".yaml") || p.ends_with(".yml") {
        Some("yaml")
    } else {
        None
    }
}

pub fn parse_json_tree(text: &str) -> Result<Value, String> {
    serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(text)).map_err(|e| e.to_string())
}

pub const TREE_INPUT_MAX: usize = 2 * 1024 * 1024;
pub const TREE_DEPTH_MAX: usize = 64;

fn value_depth(root: &Value) -> usize {
    let mut max = 0;
    let mut stack = vec![(root, 1usize)];
    while let Some((v, d)) = stack.pop() {
        max = max.max(d);
        match v {
            Value::Array(a) => stack.extend(a.iter().map(|c| (c, d + 1))),
            Value::Object(o) => stack.extend(o.values().map(|c| (c, d + 1))),
            _ => {}
        }
        if max > TREE_DEPTH_MAX {
            break;
        }
    }
    max
}

pub const TREE_YAML_INPUT_MAX: usize = 256 * 1024;
pub const TREE_YAML_NODE_MAX: usize = 200_000;

struct NodeSeed<'a>(&'a std::cell::Cell<usize>);

struct NodeVisitor<'a>(&'a std::cell::Cell<usize>);

impl NodeVisitor<'_> {
    fn tick<E: serde::de::Error>(&self) -> Result<(), E> {
        let n = self.0.get() + 1;
        self.0.set(n);
        if n > TREE_YAML_NODE_MAX {
            Err(E::custom(format!("more than {TREE_YAML_NODE_MAX} nodes after expanding aliases")))
        } else {
            Ok(())
        }
    }
}

impl<'de, 'a> serde::de::DeserializeSeed<'de> for NodeSeed<'a> {
    type Value = Value;
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(NodeVisitor(self.0))
    }
}

impl<'de, 'a> serde::de::Visitor<'de> for NodeVisitor<'a> {
    type Value = Value;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("any yaml value")
    }
    fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::Bool(v))
    }
    fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::from(v))
    }
    fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::from(v))
    }
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(serde_json::Number::from_f64(v).map(Value::Number).unwrap_or(Value::Null))
    }
    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::String(v.to_string()))
    }
    fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::String(v))
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::Null)
    }
    fn visit_none<E: serde::de::Error>(self) -> Result<Value, E> {
        self.tick::<E>()?;
        Ok(Value::Null)
    }
    fn visit_some<D: serde::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        serde::de::DeserializeSeed::deserialize(NodeSeed(self.0), d)
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        self.tick::<A::Error>()?;
        let mut out = Vec::new();
        while let Some(v) = seq.next_element_seed(NodeSeed(self.0))? {
            out.push(v);
        }
        Ok(Value::Array(out))
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        self.tick::<A::Error>()?;
        let mut out = serde_json::Map::new();
        while let Some(k) = map.next_key::<String>()? {
            self.tick::<A::Error>()?;
            let v = map.next_value_seed(NodeSeed(self.0))?;
            out.insert(k, v);
        }
        Ok(Value::Object(out))
    }
}

pub fn parse_yaml_tree(text: &str) -> Result<Value, String> {
    if text.len() > TREE_YAML_INPUT_MAX {
        return Err(format!("yaml input larger than {} bytes", TREE_YAML_INPUT_MAX));
    }
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let counter = std::cell::Cell::new(0usize);
    let de = serde_norway::Deserializer::from_str(body);
    serde::de::DeserializeSeed::deserialize(NodeSeed(&counter), de).map_err(|e| e.to_string())
}

pub fn parse_tree(format: &str, text: &str) -> Result<Value, String> {
    if text.len() > TREE_INPUT_MAX {
        return Err(format!("input larger than {} bytes", TREE_INPUT_MAX));
    }
    let v = match format {
        "yaml" => parse_yaml_tree(text)?,
        _ => parse_json_tree(text)?,
    };
    if value_depth(&v) > TREE_DEPTH_MAX {
        return Err(format!("nesting deeper than {TREE_DEPTH_MAX}"));
    }
    Ok(v)
}
