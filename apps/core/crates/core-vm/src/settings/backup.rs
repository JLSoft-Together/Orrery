use serde_json::Value;

pub const TOKEN_REMINDER_KEY: &str = "ccm.backup.tokenReminder";

pub fn local_writes<'a>(entries: impl IntoIterator<Item = (&'a str, &'a Value)>) -> Vec<(String, String)> {
    entries
        .into_iter()
        .filter(|(k, _)| k.starts_with("ccm.") && !k.starts_with("ccm.backup."))
        .filter_map(|(k, v)| v.as_str().map(|s| (k.to_string(), s.to_string())))
        .collect()
}

pub fn read_reminder(raw: Option<&str>) -> Vec<String> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw.unwrap_or("[]")) else { return Vec::new() };
    list.iter().filter_map(|x| x.as_str().map(str::to_string)).take(20).collect()
}

pub fn toggle_section(selected: &[String], id: &str) -> Vec<String> {
    if selected.iter().any(|s| s == id) {
        selected.iter().filter(|s| *s != id).cloned().collect()
    } else {
        selected.iter().cloned().chain(std::iter::once(id.to_string())).collect()
    }
}
