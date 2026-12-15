use serde_json::Value;

use super::model::{fits_draft, normalize_body, ImportRow, MAX_ITEMS, SCOPE_ALL};
use crate::js::js_trim;

pub const LEGACY_KEY: &str = "ccm.prompts";
pub const MIGRATED_KEY: &str = "ccm.prompts.coreMigrated";

pub fn legacy_rows(raw: Option<&str>) -> Vec<ImportRow> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    let mut rows = Vec::new();
    for r in &list {
        let (Some(name), Some(text)) = (r.get("name").and_then(Value::as_str), r.get("text").and_then(Value::as_str)) else { continue };
        let wanted = r.get("scope").and_then(Value::as_str).unwrap_or(SCOPE_ALL);
        let mut row = ImportRow { title: js_trim(name).to_string(), body: normalize_body(text), scope: if wanted == "global" { SCOPE_ALL.to_string() } else { wanted.to_string() } };
        if fits_draft(&row.title, &row.body, &row.scope).is_some() {
            row.scope = SCOPE_ALL.to_string();
        }
        if fits_draft(&row.title, &row.body, &row.scope).is_some() || rows.len() >= MAX_ITEMS {
            continue;
        }
        rows.push(row);
    }
    rows
}
