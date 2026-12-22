use super::channels::{bool_of, list_of, num_of, str_of};
use serde_json::Value;

pub const DB_PAGE: usize = 200;
pub const SQL_MAX: usize = 20_000;
pub const CELL_SHOWN: usize = 400;
pub const COLS_SHOWN: usize = 6;
pub const FIELDS_SHOWN: usize = 200;
pub const PREF_STRING_MAX: usize = 100_000;
pub const PREF_SET_MAX: usize = 1000;
pub const PREF_TYPES: [&str; 6] = ["string", "int", "long", "float", "boolean", "set"];
const SECRET_WORDS: [&str; 5] = ["token", "secret", "password", "key", "auth"];

pub fn is_sensitive(name: &str) -> bool {
    let n = name.to_lowercase();
    SECRET_WORDS.iter().any(|w| n.contains(w))
}

pub fn masked() -> String {
    "\u{2022}".repeat(8)
}

#[derive(Clone, Debug, PartialEq)]
pub struct DataFile {
    pub name: String,
    pub size: Option<f64>,
    pub wal: bool,
    pub prefs: bool,
}

pub fn parse_files(v: &Value) -> Vec<DataFile> {
    let one = |key: &str, prefs: bool| {
        list_of(v, key).iter().filter_map(move |f| Some(DataFile { name: str_of(f, "name")?.to_owned(), size: num_of(f, "size"), wal: bool_of(f, "wal"), prefs })).collect::<Vec<_>>()
    };
    let mut all = one("databases", false);
    all.extend(one("prefs", true));
    all
}

#[derive(Clone, Debug, PartialEq)]
pub struct DbTable {
    pub name: String,
    pub kind: String,
    pub rows: Option<f64>,
}

pub fn parse_tables(v: &Value) -> Vec<DbTable> {
    list_of(v, "tables")
        .iter()
        .filter_map(|t| Some(DbTable { name: str_of(t, "name")?.to_owned(), kind: str_of(t, "type").unwrap_or("table").to_owned(), rows: num_of(t, "rows") }))
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Null,
    Text(String),
    Blob(u64),
}

impl Cell {
    pub fn parse(v: &Value) -> Cell {
        match v {
            Value::String(s) => Cell::Text(s.clone()),
            Value::Number(n) => Cell::Text(n.to_string()),
            Value::Bool(b) => Cell::Text(u8::from(*b).to_string()),
            Value::Object(o) => Cell::Blob(o.get("blob").and_then(Value::as_u64).unwrap_or(0)),
            Value::Null | Value::Array(_) => Cell::Null,
        }
    }

    pub fn short(&self) -> Option<String> {
        match self {
            Cell::Text(s) => {
                let one: String = s.chars().take(CELL_SHOWN).map(|c| if c.is_control() { ' ' } else { c }).collect();
                Some(if s.chars().count() > CELL_SHOWN { format!("{one}\u{2026}") } else { one })
            }
            Cell::Null => Some("NULL".to_owned()),
            Cell::Blob(_) => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DbRows {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
    pub total: Option<f64>,
    pub truncated: bool,
}

pub fn parse_rows(v: &Value) -> DbRows {
    DbRows {
        columns: list_of(v, "columns").iter().filter_map(Value::as_str).map(str::to_owned).collect(),
        rows: list_of(v, "rows").iter().map(|r| r.as_array().map(|c| c.iter().map(Cell::parse).collect()).unwrap_or_default()).collect(),
        total: num_of(v, "total"),
        truncated: bool_of(v, "truncated"),
    }
}

pub fn hidden(column: &str, cell: &Cell, reveal: bool) -> bool {
    !reveal && *cell != Cell::Null && is_sensitive(column)
}

pub fn last_page(total: Option<f64>) -> Option<usize> {
    total.map(|t| (t.max(0.0) as usize).saturating_sub(1) / DB_PAGE)
}

pub fn next_page(page: usize, delta: isize, total: Option<f64>) -> Option<usize> {
    let next = page.checked_add_signed(delta)?;
    match last_page(total) {
        Some(last) if next > last => None,
        None if delta > 0 => None,
        _ => Some(next),
    }
}

pub fn valid_sql(sql: &str) -> bool {
    let s = sql.trim();
    !s.is_empty() && s.encode_utf16().count() <= SQL_MAX
}

#[derive(Clone, Debug, PartialEq)]
pub struct PrefEntry {
    pub key: String,
    pub kind: String,
    pub raw: Value,
}

impl PrefEntry {
    pub fn sensitive(&self) -> bool {
        is_sensitive(&self.key)
    }

    pub fn editable(&self) -> bool {
        !self.sensitive() && PREF_TYPES.contains(&self.kind.as_str())
    }

    pub fn shown(&self) -> String {
        match &self.raw {
            Value::Array(a) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "),
            v => v.as_str().unwrap_or("").to_owned(),
        }
    }

    pub fn edit_text(&self) -> String {
        match &self.raw {
            Value::Array(a) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"),
            v => v.as_str().unwrap_or("").to_owned(),
        }
    }
}

pub fn parse_prefs(v: &Value) -> Vec<PrefEntry> {
    list_of(v, "entries")
        .iter()
        .filter_map(|e| Some(PrefEntry { key: e.get("key")?.as_str()?.to_owned(), kind: str_of(e, "type").unwrap_or("").to_owned(), raw: e.get("value").cloned().unwrap_or(Value::Null) }))
        .collect()
}

fn integer(s: &str) -> Option<i64> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i64>().ok()).flatten()
}

pub fn pref_after(kind: &str, text: &str) -> Option<Value> {
    match kind {
        "string" => (text.encode_utf16().count() <= PREF_STRING_MAX).then(|| Value::from(text)),
        "set" => {
            let items: Vec<Value> = if text.is_empty() { Vec::new() } else { text.split('\n').map(Value::from).collect() };
            (items.len() <= PREF_SET_MAX).then_some(Value::Array(items))
        }
        "boolean" => Some(text.trim()).filter(|t| matches!(*t, "true" | "false")).map(Value::from),
        "int" => integer(text.trim()).filter(|n| i32::try_from(*n).is_ok()).map(|n| Value::from(n.to_string())),
        "long" => integer(text.trim()).map(|n| Value::from(n.to_string())),
        "float" => Some(text.trim()).filter(|t| t.parse::<f64>().is_ok_and(f64::is_finite)).map(Value::from),
        _ => None,
    }
}

pub fn data_error_key(code: &str) -> (&'static str, bool) {
    let key = match code {
        "not-debuggable" => "devices.appdata.err.notDebuggable",
        "unknown-package" => "devices.appdata.err.unknownPackage",
        "cancelled" => "devices.appdata.err.cancelled",
        "empty" => "devices.appdata.err.empty",
        "too-large" => "devices.appdata.err.tooLarge",
        "bad-archive" => "devices.appdata.err.badArchive",
        "timeout" => "devices.appdata.err.timeout",
        "denied" | "invalid" => "devices.appdata.err.denied",
        "not-connected" => "devices.err.notConnected",
        "adb-missing" => "devices.err.adbMissing",
        "busy" => "devices.err.busy",
        "changed" => "devices.err.changed",
        "no-original" => "devices.err.noOriginal",
        "gone" => "devices.err.gone",
        "not-sqlite" => "devices.err.notSqlite",
        "pull-failed" => "devices.err.pullFailed",
        "sql-rejected" => return ("devices.err.sqlRejected", true),
        "sql-error" => return ("devices.err.sqlError", true),
        "write-failed" => return ("devices.err.writeFailed", true),
        "partial" => return ("devices.err.partial", true),
        "clear-failed" => return ("devices.err.clearFailed", true),
        _ => "devices.appdata.err.other",
    };
    (key, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn secrets_are_found_by_name_and_masked_until_revealed() {
        for n in ["auth_token", "PASSWORD", "apiKey", "client_secret", "Authorization"] {
            assert!(is_sensitive(n), "{n}");
        }
        assert!(!is_sensitive("title"));
        let c = Cell::Text("abc".into());
        assert!(hidden("token", &c, false) && !hidden("token", &c, true) && !hidden("token", &Cell::Null, false) && !hidden("name", &c, false));
    }

    #[test]
    fn cells_rows_and_pages() {
        let r = parse_rows(&json!({ "columns": ["a", "b", "c"], "rows": [[1, null, { "blob": 4 }]], "total": 401, "truncated": false }));
        assert_eq!(r.rows[0], vec![Cell::Text("1".into()), Cell::Null, Cell::Blob(4)]);
        assert_eq!(Cell::Text("a\nb".into()).short().unwrap(), "a b");
        assert_eq!(Cell::Text("x".repeat(500)).short().unwrap().chars().count(), CELL_SHOWN + 1);
        assert_eq!(last_page(r.total), Some(2));
        assert_eq!((last_page(Some(0.0)), last_page(Some(200.0)), last_page(None)), (Some(0), Some(0), None));
        assert_eq!((next_page(0, -1, r.total), next_page(1, 1, r.total), next_page(2, 1, r.total), next_page(0, 1, None)), (None, Some(2), None, None));
        assert!(valid_sql(" select 1 ") && !valid_sql("  ") && !valid_sql(&"a".repeat(SQL_MAX + 1)));
    }

    #[test]
    fn pref_values_follow_their_type() {
        assert_eq!(pref_after("int", " -5 "), Some(json!("-5")));
        assert_eq!(pref_after("int", "2147483648"), None);
        assert_eq!(pref_after("long", "2147483648"), Some(json!("2147483648")));
        assert_eq!(pref_after("long", "+1"), None);
        assert_eq!(pref_after("float", "1.5"), Some(json!("1.5")));
        assert_eq!(pref_after("float", "inf"), None);
        assert_eq!(pref_after("boolean", "yes"), None);
        assert_eq!(pref_after("set", "a\nb"), Some(json!(["a", "b"])));
        assert_eq!(pref_after("set", ""), Some(json!([])));
        assert_eq!(pref_after("map", "x"), None);
        let p = parse_prefs(&json!({ "entries": [{ "key": "s", "type": "set", "value": ["x", "y"] }, { "key": "auth", "type": "string", "value": "v" }, { "key": "", "type": "string", "value": "" }] }));
        assert_eq!((p.len(), p[0].edit_text().as_str(), p[0].shown().as_str()), (3, "x\ny", "x, y"));
        assert!(p[0].editable() && !p[1].editable());
    }
}
