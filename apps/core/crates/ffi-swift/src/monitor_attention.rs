use core_store::model::{CacheTtl, TerminalStatus};
use core_store::Agent;
use core_vm::derive::attention::{cache_state, format_usd};
use core_vm::derive::board::{lane_sessions, LaneSource};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CacheStateDto {
    pub expires_at_ms: i64,
    pub expired: bool,
    pub extra_cost: Option<f64>,
    pub tokens: u64,
}

fn word<T: serde::de::DeserializeOwned>(raw: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(raw.to_string())).ok()
}

#[uniffi::export]
pub fn monitor_cache_state(
    cache_at: Option<String>,
    cache_ttl: Option<String>,
    context_tokens: Option<u64>,
    model: Option<String>,
    terminal_status: String,
    now_ms: i64,
) -> Option<CacheStateDto> {
    let status: TerminalStatus = word(&terminal_status)?;
    let mut value = serde_json::json!({ "id": "-", "terminalId": "-", "role": "main", "status": "idle" });
    if let Some(obj) = value.as_object_mut() {
        if let Some(v) = cache_at {
            obj.insert("cacheAt".into(), v.into());
        }
        if let Some(v) = cache_ttl.filter(|t| word::<CacheTtl>(t).is_some()) {
            obj.insert("cacheTtl".into(), v.into());
        }
        if let Some(v) = context_tokens {
            obj.insert("contextTokens".into(), v.into());
        }
        if let Some(v) = model {
            obj.insert("model".into(), v.into());
        }
    }
    let agent: Agent = serde_json::from_value(value).ok()?;
    cache_state(Some(&agent), status, now_ms).map(|c| CacheStateDto { expires_at_ms: c.expires_at, expired: c.expired, extra_cost: c.extra_cost, tokens: c.tokens })
}

#[uniffi::export]
pub fn monitor_format_usd(value: f64) -> String {
    format_usd(value)
}

#[uniffi::export]
pub fn monitor_lanes_json(rows_json: String, by_agent: bool) -> String {
    let rows: Vec<LaneSource> = serde_json::from_str(&rows_json).unwrap_or_default();
    serde_json::to_string(&lane_sessions(&rows, by_agent)).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_state_warm_then_cold() {
        let at = "2026-12-17T10:00:00.000Z".to_string();
        let base = 1_797_501_600_000_i64;
        let args = |now| monitor_cache_state(Some(at.clone()), Some("5m".into()), Some(120_000), Some("claude-sonnet-4-5".into()), "idle".into(), now);
        let warm = args(base + 60_000).unwrap();
        assert!(!warm.expired);
        assert_eq!(warm.tokens, 120_000);
        assert_eq!(warm.expires_at_ms - base, 300_000);
        assert!(args(base + 301_000).unwrap().expired);
    }

    #[test]
    fn cache_state_none_when_working_or_missing() {
        assert!(monitor_cache_state(Some("2026-12-17T10:00:00.000Z".into()), Some("5m".into()), Some(10), None, "working".into(), 0).is_none());
        assert!(monitor_cache_state(None, Some("5m".into()), Some(10), None, "idle".into(), 0).is_none());
        assert!(monitor_cache_state(Some("2026-12-17T10:00:00.000Z".into()), Some("5m".into()), Some(10), None, "bogus".into(), 0).is_none());
    }

    #[test]
    fn usd_format() {
        assert_eq!(monitor_format_usd(0.004), "<$0.01");
        assert_eq!(monitor_format_usd(1.234), "$1.23");
        assert_eq!(monitor_format_usd(12.34), "$12.3");
    }

    #[test]
    fn lanes_by_agent_orders_providers() {
        let rows = r#"[
            {"id":"a","status":"working","provider":"codex","lastActivityAt":"2026-12-17T10:00:00.000Z"},
            {"id":"b","status":"waiting","provider":"claude","lastActivityAt":"2026-12-17T09:00:00.000Z"},
            {"id":"c","status":"stale","provider":"claude"}
        ]"#;
        let out: serde_json::Value = serde_json::from_str(&monitor_lanes_json(rows.into(), true)).unwrap();
        let lanes = out.as_array().unwrap();
        assert_eq!(lanes[0]["key"], "claude");
        assert_eq!(lanes[0]["needs"], 1);
        assert_eq!(lanes[0]["ended"][0], "c");
        assert_eq!(lanes[1]["key"], "codex");
    }

    #[test]
    fn lanes_bad_json_is_empty() {
        assert_eq!(monitor_lanes_json("nope".into(), false), "[]");
    }
}
