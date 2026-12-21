use super::prefs::Prefs;
use core_vm::settings::backup::{local_writes, toggle_section};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const PICK: &str = "ccm:backup-pick";
pub const APPLY: &str = "ccm:backup-apply";
pub const RELAUNCH: &str = "ccm:backup-relaunch";
pub const SECTIONS: [&str; 9] = ["appearance", "settings", "workspace", "notes", "names", "devices", "run", "updates", "github"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub id: String,
    pub count: u64,
    pub missing: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub token: String,
    pub file: String,
    pub app: String,
    pub platform: String,
    pub created_at: String,
    pub sections: Vec<Section>,
    pub github: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreError {
    Cancelled,
    Invalid,
    TooLarge,
    Read,
    Expired,
    Write,
    Unknown,
}

impl RestoreError {
    pub fn from_code(code: &str) -> RestoreError {
        match code {
            "cancelled" => RestoreError::Cancelled,
            "invalid" => RestoreError::Invalid,
            "too-large" => RestoreError::TooLarge,
            "read" => RestoreError::Read,
            "expired" => RestoreError::Expired,
            "write" => RestoreError::Write,
            _ => RestoreError::Unknown,
        }
    }

    pub fn key(self) -> Option<&'static str> {
        match self {
            RestoreError::Cancelled => None,
            RestoreError::Invalid => Some("w6.restore.err.invalid"),
            RestoreError::TooLarge => Some("w6.restore.err.tooLarge"),
            RestoreError::Read => Some("w6.restore.err.read"),
            RestoreError::Expired => Some("w6.restore.err.expired"),
            RestoreError::Write => Some("w6.restore.err.write"),
            RestoreError::Unknown => Some("w6.restore.err.unknown"),
        }
    }
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn failure(v: &Value) -> Option<RestoreError> {
    (v.get("ok") != Some(&Value::Bool(true))).then(|| RestoreError::from_code(v.get("error").and_then(Value::as_str).unwrap_or("")))
}

pub fn parse_preview(v: &Value) -> Result<Preview, RestoreError> {
    if let Some(e) = failure(v) {
        return Err(e);
    }
    let sections = v
        .get("sections")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|s| Section {
                    id: text(s, "id"),
                    count: s.get("count").and_then(Value::as_f64).map_or(0, |n| n.max(0.0) as u64),
                    missing: s.get("missingPaths").and_then(Value::as_array).map(|m| m.iter().filter_map(|p| p.as_str().map(str::to_owned)).collect()).unwrap_or_default(),
                })
                .filter(|s| SECTIONS.contains(&s.id.as_str()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let token = text(v, "token");
    if token.is_empty() || sections.is_empty() {
        return Err(RestoreError::Invalid);
    }
    let github = v.get("github").and_then(Value::as_array).map(|a| a.iter().filter_map(|g| g.as_str().map(str::to_owned)).take(20).collect()).unwrap_or_default();
    Ok(Preview { token, file: text(v, "file"), app: text(v, "app"), platform: text(v, "platform"), created_at: text(v, "createdAt"), sections, github })
}

pub fn when(iso: &str) -> String {
    iso.get(..16).map_or_else(|| iso.to_owned(), |s| s.replace('T', " "))
}

impl Preview {
    pub fn all_ids(&self) -> Vec<String> {
        self.sections.iter().map(|s| s.id.clone()).collect()
    }

    pub fn toggled(&self, selected: &[String], id: &str) -> Vec<String> {
        if self.sections.iter().any(|s| s.id == id) { toggle_section(selected, id) } else { selected.to_vec() }
    }

    pub fn apply_args(&self, selected: &[String]) -> Vec<Value> {
        let picked: Vec<&str> = self.sections.iter().map(|s| s.id.as_str()).filter(|id| selected.iter().any(|s| s == id)).collect();
        vec![json!(self.token), json!(picked), json!(self.file)]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    pub local: BTreeMap<String, String>,
    pub github: Vec<String>,
    pub stored: bool,
}

pub fn parse_applied(v: &Value) -> Result<Applied, RestoreError> {
    if let Some(e) = failure(v) {
        return Err(e);
    }
    let local = v.get("local").and_then(Value::as_object).map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect()).unwrap_or_default();
    let github = v.get("github").and_then(Value::as_array).map(|a| a.iter().filter_map(|g| g.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    Ok(Applied { local, github, stored: v.get("stored") == Some(&Value::Bool(true)) })
}

pub fn apply_local(prefs: &mut Prefs, local: &BTreeMap<String, String>) -> usize {
    if local.is_empty() {
        return 0;
    }
    let values: Vec<(String, Value)> = local.iter().map(|(k, v)| (k.clone(), Value::String(v.clone()))).collect();
    let writes = local_writes(values.iter().map(|(k, v)| (k.as_str(), v)));
    let mut applied = 0;
    if let Some((_, raw)) = writes.iter().find(|(k, _)| k == crate::host::extras::PAGE_PREFS_KEY)
        && let Ok(restored) = serde_json::from_str::<Prefs>(raw)
    {
        *prefs = restored.sanitized();
        applied += 1;
    }
    for (k, v) in writes.into_iter().filter(|(k, _)| k != crate::host::extras::PAGE_PREFS_KEY) {
        prefs.ccm.insert(k, v);
        applied += 1;
    }
    super::pref_defs::sanitize_bag(&mut prefs.ccm);
    applied
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview() -> Value {
        json!({
            "ok": true, "token": "t1", "file": "orrery-2026-12-21.json", "app": "1.2.3", "platform": "win32", "createdAt": "2026-12-21T00:00:00Z",
            "sections": [{"id": "appearance", "count": 3, "missingPaths": []}, {"id": "run", "count": 2, "missingPaths": ["C:\\gone"]}, {"id": "bogus", "count": 1, "missingPaths": []}],
            "github": ["octo"]
        })
    }

    #[test]
    fn preview_parses_known_sections_only() {
        let p = parse_preview(&preview()).unwrap();
        assert_eq!(p.file, "orrery-2026-12-21.json");
        assert_eq!(p.all_ids(), ["appearance", "run"]);
        assert_eq!(p.sections[1].missing, ["C:\\gone"]);
        assert_eq!(p.github, ["octo"]);
    }

    #[test]
    fn failures_map_to_errors_and_cancel_is_silent() {
        assert_eq!(parse_preview(&json!({"ok": false, "error": "cancelled"})), Err(RestoreError::Cancelled));
        assert_eq!(RestoreError::Cancelled.key(), None);
        assert_eq!(parse_preview(&json!({"ok": false, "error": "too-large"})), Err(RestoreError::TooLarge));
        assert_eq!(parse_preview(&json!({"ok": false, "error": "zzz"})), Err(RestoreError::Unknown));
        assert_eq!(parse_preview(&json!({"ok": true, "token": "", "sections": []})), Err(RestoreError::Invalid));
        assert_eq!(parse_applied(&json!({"ok": false, "error": "expired"})), Err(RestoreError::Expired));
        assert_eq!(RestoreError::Expired.key(), Some("w6.restore.err.expired"));
    }

    #[test]
    fn selection_toggles_and_args_keep_section_order() {
        let p = parse_preview(&preview()).unwrap();
        let all = p.all_ids();
        let one = p.toggled(&all, "appearance");
        assert_eq!(one, ["run"]);
        assert_eq!(p.toggled(&one, "nope"), one);
        assert_eq!(p.apply_args(&all), vec![json!("t1"), json!(["appearance", "run"]), json!(p.file)]);
        assert_eq!(p.apply_args(&one), vec![json!("t1"), json!(["run"]), json!(p.file)]);
    }

    #[test]
    fn when_trims_iso_to_minutes() {
        assert_eq!(when("2026-12-21T08:30:15.123Z"), "2026-12-21 08:30");
        assert_eq!(when("bad"), "bad");
    }

    #[test]
    fn applied_reads_local_map() {
        let a = parse_applied(&json!({"ok": true, "local": {"ccm.theme": "galaxy", "n": 1}, "github": ["octo"], "stored": true})).unwrap();
        assert_eq!(a.local.len(), 1);
        assert!(a.stored);
        assert_eq!(a.github, ["octo"]);
    }

    #[test]
    fn apply_local_replaces_native_prefs_and_filters_unknown_keys() {
        let mut p = Prefs::default();
        let restored = Prefs { term_font: 18, theme: Some("galaxy".into()), ..Prefs::default() };
        let mut local = BTreeMap::new();
        local.insert(crate::host::extras::PAGE_PREFS_KEY.to_owned(), serde_json::to_string(&restored).unwrap());
        local.insert("ccm.unknownThing".to_owned(), "1".to_owned());
        local.insert("ccm.backup.tokenReminder".to_owned(), "[]".to_owned());
        let n = apply_local(&mut p, &local);
        assert_eq!(p.term_font, 18);
        assert_eq!(p.theme.as_deref(), Some("galaxy"));
        assert!(p.ccm.is_empty());
        assert_eq!(n, 2);
        assert_eq!(apply_local(&mut p, &BTreeMap::new()), 0);
    }
}
