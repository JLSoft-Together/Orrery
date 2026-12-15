use serde::{Deserialize, Serialize};

use crate::js::{js_num, js_trim};
use crate::run::lib_versions::parse::split_crlf;

macro_rules! re {
    ($src:expr, $flags:expr) => {{
        static R: std::sync::OnceLock<crate::js_re::Re> = std::sync::OnceLock::new();
        R.get_or_init(|| crate::js_re::Re::new($src, $flags))
    }};
}

pub const ROWS_PAGE: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppDbTable {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub sql: String,
    #[serde(default)]
    pub rows: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AppDbCell {
    Null,
    Blob { blob: f64 },
    Text(String),
    Num(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrefType {
    String,
    Int,
    Long,
    Float,
    Boolean,
    Set,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PrefValue {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrefEntry {
    pub key: String,
    #[serde(rename = "type")]
    pub kind: PrefType,
    pub value: PrefValue,
}

pub fn schema_prompt(pkg: &str, db: &str, table: &AppDbTable) -> String {
    let kind = if table.kind == "view" { "view" } else { "table" };
    format!("SQLite {kind} `{}` in `{db}` of {pkg}:\n\n```sql\n{}\n```\n", table.name, js_trim(&table.sql))
}

pub fn is_blob(c: &AppDbCell) -> bool {
    matches!(c, AppDbCell::Blob { .. })
}

pub fn cell_text(c: &AppDbCell) -> String {
    match c {
        AppDbCell::Null => "NULL".into(),
        AppDbCell::Blob { blob } => format!("BLOB, {} B", js_num(*blob)),
        AppDbCell::Text(s) => s.clone(),
        AppDbCell::Num(n) => js_num(*n),
    }
}

pub fn pref_input(e: &PrefEntry) -> String {
    match &e.value {
        PrefValue::Many(v) => v.join("\n"),
        PrefValue::One(s) => s.clone(),
    }
}

pub fn pref_from_input(e: &PrefEntry, text: &str) -> PrefValue {
    if e.kind != PrefType::Set {
        return PrefValue::One(if e.kind == PrefType::String { text.to_string() } else { js_trim(text).to_string() });
    }
    let mut lines: Vec<String> = split_crlf(text).into_iter().map(String::from).collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    PrefValue::Many(lines)
}

pub fn pref_valid(kind: PrefType, v: &PrefValue) -> bool {
    let PrefValue::One(v) = v else { return kind == PrefType::Set };
    match kind {
        PrefType::Boolean => v == "true" || v == "false",
        PrefType::Int => re!(r"^-?\d{1,10}$", "").is_match(v) && v.parse::<i64>().is_ok_and(|n| (-2_147_483_648..=2_147_483_647).contains(&n)),
        PrefType::Long => re!(r"^-?\d{1,19}$", "").is_match(v) && v.parse::<i128>().is_ok_and(|n| (-(1i128 << 63)..(1i128 << 63)).contains(&n)),
        PrefType::Float => re!(r"^-?(\d+(\.\d*)?|\.\d+)([eE][-+]?\d+)?$", "").is_match(v) && v.parse::<f64>().is_ok_and(f64::is_finite),
        _ => kind == PrefType::String,
    }
}

pub fn pref_shown(v: &PrefValue) -> String {
    match v {
        PrefValue::Many(l) => l.join(", "),
        PrefValue::One(s) => s.clone(),
    }
}

pub fn same_pref(a: &PrefValue, b: &PrefValue) -> bool {
    a == b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_numbers() {
        let one = |s: &str| PrefValue::One(s.into());
        assert!(pref_valid(PrefType::Int, &one("-2147483648")));
        assert!(!pref_valid(PrefType::Int, &one("2147483648")));
        assert!(pref_valid(PrefType::Long, &one("-9223372036854775808")));
        assert!(!pref_valid(PrefType::Long, &one("9223372036854775808")));
        assert!(pref_valid(PrefType::Float, &one(".5e3")));
        assert!(!pref_valid(PrefType::Float, &one("1e999")));
        assert!(!pref_valid(PrefType::Set, &one("a")));
        assert!(pref_valid(PrefType::Set, &PrefValue::Many(vec![])));
    }

    #[test]
    fn cells() {
        assert_eq!(cell_text(&serde_json::from_str("null").unwrap()), "NULL");
        assert_eq!(cell_text(&serde_json::from_str(r#"{"blob":4}"#).unwrap()), "BLOB, 4 B");
        assert_eq!(cell_text(&serde_json::from_str("3.5").unwrap()), "3.5");
        assert_eq!(cell_text(&serde_json::from_str("7").unwrap()), "7");
        assert_eq!(cell_text(&serde_json::from_str(r#""x""#).unwrap()), "x");
    }
}
