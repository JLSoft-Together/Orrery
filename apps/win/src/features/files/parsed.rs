use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::fmt;

const EXACT_MAX: f64 = 18_446_744_073_709_551_616.0;
const KEY_SHOWN: usize = 60;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    pub repeated: usize,
    pub first: String,
    pub rounded: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub value: Value,
    pub notes: Notes,
}

pub fn short_key(key: &str) -> String {
    let cut: String = key.chars().take(KEY_SHOWN).collect();
    if cut.len() < key.len() { format!("{cut}...") } else { cut }
}

impl Notes {
    pub fn number(&mut self, v: f64) {
        self.rounded |= v.fract() == 0.0 && v.abs() >= EXACT_MAX;
    }

    fn repeat(&mut self, key: &str) {
        if self.repeated == 0 {
            self.first = short_key(key);
        }
        self.repeated += 1;
    }
}

struct Node<'a>(&'a mut Notes);

impl<'de> DeserializeSeed<'de> for Node<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Node<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E: Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E: Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_i64<E: Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_u64<E: Error>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_f64<E: Error>(self, v: f64) -> Result<Value, E> {
        self.0.number(v);
        Ok(Value::from(v))
    }

    fn visit_str<E: Error>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_owned()))
    }

    fn visit_string<E: Error>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut out = Vec::new();
        while let Some(v) = seq.next_element_seed(Node(&mut *self.0))? {
            out.push(v);
        }
        Ok(Value::Array(out))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut out = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            let v = map.next_value_seed(Node(&mut *self.0))?;
            if out.contains_key(&key) {
                self.0.repeat(&key);
            }
            out.insert(key, v);
        }
        Ok(Value::Object(out))
    }
}

pub fn parse_json(text: &str) -> Result<Parsed, String> {
    let mut notes = Notes::default();
    let mut de = serde_json::Deserializer::from_str(text.strip_prefix('\u{feff}').unwrap_or(text));
    let value = Node(&mut notes).deserialize(&mut de).map_err(|e| e.to_string())?;
    de.end().map_err(|e| e.to_string())?;
    Ok(Parsed { value, notes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::json_tree::{parse_json_tree, preview_of};

    #[test]
    fn the_value_is_the_same_as_the_shared_parser() {
        for text in ["{\"a\": [1, -2, 3.5, true, null, \"x\\n\"], \"b\": {}}", "\u{feff}[]", "9007199254740993", "\"s\"", "{\"a\": 1, \"a\": 2}"] {
            assert_eq!(parse_json(text).map(|p| p.value), parse_json_tree(text), "{text}");
        }
        for bad in ["{oops", "", "[1,]", "{} x", "nul"] {
            assert_eq!(parse_json(bad).map(|p| p.value), parse_json_tree(bad), "{bad}");
        }
    }

    #[test]
    fn repeated_keys_and_rounded_numbers_are_noted() {
        let notes = |t: &str| parse_json(t).expect("json").notes;
        assert_eq!(notes("{\"a\": 1, \"b\": {\"k\": 1, \"k\": 2, \"k\": 3}, \"a\": 2}"), Notes { repeated: 3, first: "k".into(), rounded: false });
        assert_eq!(notes("[{\"a\": 1}, {\"a\": 2}]"), Notes::default());
        assert!(notes("[123456789012345678901234567890]").rounded);
        assert!(!notes("[18446744073709551615, -9223372036854775808, 1.5]").rounded);
        assert_eq!(preview_of(&parse_json("9007199254740993").expect("json").value), "9007199254740993");
    }

    #[test]
    fn deep_json_is_an_error() {
        assert!(parse_json(&"[".repeat(1 << 20)).is_err());
        assert!(parse_json(&"{\"a\":".repeat(1 << 18)).is_err());
    }
}
