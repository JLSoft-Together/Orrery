use super::parsed::{Notes, Parsed, short_key};
use granit_parser::{Event, Options, Parser, ScalarStyle};
use serde_json::{Map, Number, Value};

pub const DEPTH_MAX: usize = 100;
pub const NODES_MAX: usize = 500_000;

enum Open {
    List(Vec<Value>),
    Map(Map<String, Value>, Option<String>),
}

struct Builder {
    open: Vec<Open>,
    root: Option<Value>,
    nodes: usize,
    documents: usize,
    notes: Notes,
}

fn number(t: &str, notes: &mut Notes) -> Option<Value> {
    if let Ok(i) = t.parse::<i64>() {
        return Some(Value::from(i));
    }
    if let Ok(u) = t.parse::<u64>() {
        return Some(Value::from(u));
    }
    let looks = t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-')) && t.chars().any(|c| c.is_ascii_digit());
    let v = looks.then(|| t.parse::<f64>().ok()).flatten()?;
    notes.number(v);
    Number::from_f64(v).map(Value::Number)
}

fn ambiguous_number(t: &str) -> bool {
    let body = t.strip_prefix(['-', '+']).unwrap_or(t);
    let low = body.to_ascii_lowercase();
    let mut head = body.chars();
    let leading_zero = head.next() == Some('0') && head.next().is_some_and(|c| c.is_ascii_digit()) && body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '_' | 'e' | 'E' | '+' | '-'));
    let radix = low.starts_with("0x") || low.starts_with("0o") || low.starts_with("0b");
    let underscored = body.contains('_') && body.chars().all(|c| c.is_ascii_digit() || c == '_') && body.chars().any(|c| c.is_ascii_digit());
    (leading_zero && !looks_like_a_date(body)) || radix || underscored || matches!(low.as_str(), ".inf" | ".nan")
}

fn looks_like_a_date(t: &str) -> bool {
    let parts: Vec<&str> = t.split('-').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn plain(t: &str, notes: &mut Notes) -> Result<Value, String> {
    if matches!(t.to_ascii_lowercase().as_str(), "yes" | "no" | "on" | "off" | "y" | "n") {
        return Err(format!("ambiguous boolean {t}, quote it or use true / false"));
    }
    if ambiguous_number(t) {
        return Err(format!("ambiguous number {}, quote it", short_key(t)));
    }
    Ok(match t {
        "" | "~" | "null" | "Null" | "NULL" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        _ => number(t, notes).unwrap_or_else(|| Value::String(t.to_owned())),
    })
}

impl Builder {
    fn wants_key(&self) -> bool {
        matches!(self.open.last(), Some(Open::Map(_, None)))
    }

    fn count(&mut self, anchor: usize, tagged: bool) -> Result<(), String> {
        if anchor != 0 {
            return Err("anchors are not supported".into());
        }
        if tagged {
            return Err("tags are not supported".into());
        }
        self.nodes += 1;
        if self.nodes > NODES_MAX {
            return Err(format!("more than {NODES_MAX} values"));
        }
        Ok(())
    }

    fn put(&mut self, v: Value) {
        match self.open.last_mut() {
            Some(Open::List(list)) => list.push(v),
            Some(Open::Map(map, key)) => {
                if let Some(k) = key.take() {
                    map.insert(k, v);
                }
            }
            None => self.root = Some(v),
        }
    }

    fn start(&mut self, open: Open) -> Result<(), String> {
        if self.wants_key() {
            return Err("only plain text keys are supported".into());
        }
        if self.open.len() >= DEPTH_MAX {
            return Err(format!("nested deeper than {DEPTH_MAX} levels"));
        }
        self.open.push(open);
        Ok(())
    }

    fn scalar(&mut self, text: &str, style: ScalarStyle) -> Result<(), String> {
        if let Some(Open::Map(map, key @ None)) = self.open.last_mut() {
            if style == ScalarStyle::Plain && text == "<<" {
                return Err("merge keys are not supported".into());
            }
            if map.contains_key(text) {
                return Err(format!("duplicate key {}", short_key(text)));
            }
            *key = Some(text.to_owned());
            return Ok(());
        }
        let v = if style == ScalarStyle::Plain { plain(text, &mut self.notes)? } else { Value::String(text.to_owned()) };
        self.put(v);
        Ok(())
    }

    fn take(&mut self, ev: &Event<'_>) -> Result<(), String> {
        match ev {
            Event::Alias(_) => return Err("aliases are not supported".into()),
            Event::DocumentStart(..) => {
                self.documents += 1;
                if self.documents > 1 {
                    return Err("several documents are not supported".into());
                }
            }
            Event::Scalar(text, style, anchor, tag) => {
                self.count(*anchor, tag.is_some())?;
                self.scalar(text, *style)?;
            }
            Event::SequenceStart(_, anchor, tag) => {
                self.count(*anchor, tag.is_some())?;
                self.start(Open::List(Vec::new()))?;
            }
            Event::MappingStart(_, anchor, tag) => {
                self.count(*anchor, tag.is_some())?;
                self.start(Open::Map(Map::new(), None))?;
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let v = match self.open.pop() {
                    Some(Open::List(list)) => Value::Array(list),
                    Some(Open::Map(map, _)) => Value::Object(map),
                    None => return Err("unexpected end".into()),
                };
                self.put(v);
            }
            _ => {}
        }
        Ok(())
    }
}

pub fn parse_yaml(src: &str) -> Result<Parsed, String> {
    let mut options = Options::default();
    options.emit_comments = false;
    options.flow_nesting_limit = DEPTH_MAX;
    options.block_nesting_limit = DEPTH_MAX;
    let mut parser = Parser::new_from_str_with_options(src.strip_prefix('\u{feff}').unwrap_or(src), options);
    let mut b = Builder { open: Vec::new(), root: None, nodes: 0, documents: 0, notes: Notes::default() };
    while let Some(next) = parser.next_event() {
        let (ev, span) = next.map_err(|e| e.to_string())?;
        b.take(&ev).map_err(|e| format!("{e} (line {})", span.start.line()))?;
    }
    Ok(Parsed { value: b.root.unwrap_or(Value::Null), notes: b.notes })
}

#[cfg(test)]
#[path = "yaml_tests.rs"]
mod tests;
