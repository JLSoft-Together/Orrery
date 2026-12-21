use core_vm::text::{MASK, mask_secrets};
use serde_json::Value;

pub const DOT: char = '•';
const DOTS_MAX: usize = 32;
const DETAIL_MAX: usize = 160;

pub fn dots(text: &str) -> String {
    DOT.to_string().repeat(text.chars().count().min(DOTS_MAX))
}

pub fn clean_detail(text: &str, secret: &str) -> String {
    let s = secret.trim();
    let scrubbed = if s.chars().count() >= 4 { text.replace(s, MASK) } else { text.to_owned() };
    mask_secrets(&scrubbed, "", "").chars().take(DETAIL_MAX).collect()
}

pub fn failure(v: &Value) -> Option<String> {
    if v.get("ok") != Some(&Value::Bool(false)) {
        return None;
    }
    let code = ["error", "code"].iter().find_map(|k| v.get(*k).and_then(Value::as_str).filter(|s| !s.is_empty()));
    Some(code.unwrap_or("failed").to_owned())
}

pub fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

pub fn typed(text: &str) -> Option<String> {
    let t = text.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dots_hide_every_char_and_stay_capped() {
        assert_eq!(dots("abc"), "•••");
        assert_eq!(dots(""), "");
        assert_eq!(dots(&"x".repeat(200)).chars().count(), DOTS_MAX);
        assert!(!dots("123456:secret").contains("secret"));
    }

    #[test]
    fn detail_scrubs_the_typed_secret_and_known_tokens() {
        let d = clean_detail("bad key sk-live-abcdef12345 and ghp_abcdefghijklmnopqrstuvwxyz0123456789", "sk-live-abcdef12345");
        assert!(!d.contains("sk-live-abcdef12345"), "{d}");
        assert!(!d.contains("ghp_abcdefghijklmnop"), "{d}");
        assert!(clean_detail(&"y".repeat(900), "").chars().count() <= DETAIL_MAX);
    }

    #[test]
    fn failure_reads_error_or_code() {
        assert_eq!(failure(&json!({"ok": false, "error": "invalid-token"})).as_deref(), Some("invalid-token"));
        assert_eq!(failure(&json!({"ok": false, "code": "badInput"})).as_deref(), Some("badInput"));
        assert_eq!(failure(&json!({"ok": false})).as_deref(), Some("failed"));
        assert_eq!(failure(&json!({"ok": true})), None);
        assert_eq!(failure(&json!({"id": "a"})), None);
        assert_eq!(typed("  x "), Some("x".into()));
        assert_eq!(typed("   "), None);
    }
}
