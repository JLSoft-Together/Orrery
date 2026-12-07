use std::path::Path;
use std::sync::Arc;

use core_store::extra::{LimitWindow, PlanLimits};
use core_store::model::CompactTrigger;
use core_transcript::sidefiles::SideFiles;
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::{Map, Value};

pub fn system_key() -> &'static str {
    static KEY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    KEY.get_or_init(core_bridge::homekey::system_key)
}

pub const COMPACT_STALE_MS: i64 = 15 * 60_000;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookRecord {
    pub session_id: String,
    pub at: String,
    pub compacting_since: Option<String>,
    pub compact_trigger: Option<CompactTrigger>,
    pub denied_count: f64,
    pub denied_tools: Arc<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusLineRecord {
    pub session_id: String,
    pub at: String,
    pub cost_usd: Option<f64>,
    pub context_window: Option<f64>,
    pub context_pct: Option<f64>,
    pub buffer_pct: Option<f64>,
    pub five_hour: Option<LimitWindow>,
    pub seven_day: Option<LimitWindow>,
    pub home_key: Option<String>,
}

fn read<T: for<'de> Deserialize<'de>>(op: &str, dir: &Path, now: i64) -> Vec<T> {
    let mut m = Map::new();
    m.insert("dir".into(), Value::from(dir.to_string_lossy().into_owned()));
    m.insert("now".into(), Value::from(now as f64));
    let Some(Ok(reply)) = SideFiles.handle(op, &m) else { return Vec::new() };
    let Some(Value::Array(records)) = reply.get("records") else { return Vec::new() };
    records.iter().filter_map(|r| serde_json::from_value(r.clone()).ok()).collect()
}

pub fn read_hooks(dir: &Path, now: i64) -> Vec<HookRecord> {
    read("sidefiles.hooks", dir, now)
}

pub fn read_status_lines(dir: &Path, now: i64) -> Vec<StatusLineRecord> {
    read("sidefiles.statusline", dir, now)
}

fn newer(a: &StatusLineRecord, b: &StatusLineRecord) -> bool {
    a.at.encode_utf16().cmp(b.at.encode_utf16()).is_gt()
}

fn plan_of(r: &StatusLineRecord) -> PlanLimits {
    PlanLimits { updated_at: r.at.clone(), five_hour: r.five_hour.clone(), seven_day: r.seven_day.clone(), plan: None, by_home: None }
}

pub fn latest_limits(records: &[StatusLineRecord], system_key: &str) -> Option<PlanLimits> {
    let mut best: IndexMap<&str, &StatusLineRecord> = IndexMap::new();
    for r in records {
        if r.five_hour.is_none() && r.seven_day.is_none() {
            continue;
        }
        let key = r.home_key.as_deref().unwrap_or(system_key);
        if best.get(key).is_none_or(|b| newer(r, b)) {
            best.insert(key, r);
        }
    }
    let mut keys: Vec<&str> = best.keys().copied().collect();
    keys.sort_by_key(|k| (*k != system_key, *k));
    let top = match best.get(system_key) {
        Some(r) => *r,
        None => best.values().copied().fold(None, |acc: Option<&StatusLineRecord>, r| match acc {
            Some(a) if !newer(r, a) => Some(a),
            _ => Some(r),
        })?,
    };
    let mut out = plan_of(top);
    out.by_home = Some(keys.into_iter().map(|k| (k.to_string(), plan_of(best[k]))).collect());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(id: &str, at: &str, pct: f64, home: Option<&str>) -> StatusLineRecord {
        let w: LimitWindow = serde_json::from_value(serde_json::json!({ "usedPct": pct })).unwrap();
        StatusLineRecord {
            session_id: id.into(),
            at: at.into(),
            cost_usd: None,
            context_window: None,
            context_pct: None,
            buffer_pct: None,
            five_hour: Some(w),
            seven_day: None,
            home_key: home.map(String::from),
        }
    }

    #[test]
    fn two_homes_give_two_entries_and_old_samples_count_as_system() {
        let records = vec![
            rec("a", "2026-10-07T10:00:00.000Z", 10.0, None),
            rec("b", "2026-10-07T09:00:00.000Z", 20.0, Some("sys")),
            rec("c", "2026-10-07T11:00:00.000Z", 70.0, Some("0123456789ab")),
            rec("d", "2026-10-07T08:00:00.000Z", 5.0, Some("0123456789ab")),
        ];
        let l = latest_limits(&records, "sys").unwrap();
        let by = l.by_home.as_ref().unwrap();
        assert_eq!(by.keys().map(String::as_str).collect::<Vec<_>>(), ["sys", "0123456789ab"]);
        assert_eq!(by["sys"].updated_at, "2026-10-07T10:00:00.000Z");
        assert_eq!(by["0123456789ab"].five_hour.as_ref().unwrap().used_pct.0, 70.0);
        assert_eq!(l.updated_at, "2026-10-07T10:00:00.000Z");
        let only_other = latest_limits(&records[2..], "sys").unwrap();
        assert_eq!(only_other.updated_at, "2026-10-07T11:00:00.000Z");
        assert_eq!(only_other.by_home.unwrap().len(), 1);
        assert!(latest_limits(&[], "sys").is_none());
    }

    #[test]
    fn parses_numbers_and_picks_the_newest_limits() {
        let dir = std::env::temp_dir().join(format!("ccm-sl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = "11111111-2222-3333-4444-555555555555";
        let b = "66666666-7777-8888-9999-000000000000";
        std::fs::write(dir.join(format!("{a}.json")), r#"{"sessionId":"11111111-2222-3333-4444-555555555555","at":"2026-10-07T10:00:00.000Z","costUsd":1.25,"contextWindow":1000000.4,"contextPct":120,"fiveHour":{"usedPct":140,"resetsAt":"2026-10-07T12:00:00.000Z"}}"#).unwrap();
        std::fs::write(dir.join(format!("{b}.json")), r#"{"sessionId":"66666666-7777-8888-9999-000000000000","at":"2026-10-07T11:00:00.000Z","sevenDay":{"usedPct":5}}"#).unwrap();
        let now = core_store::time::now_ms();
        let records = read_status_lines(&dir, now);
        assert_eq!(records.len(), 2);
        let ra = records.iter().find(|r| r.session_id == a).unwrap();
        assert_eq!((ra.cost_usd, ra.context_window, ra.context_pct), (Some(1.25), Some(1_000_000.0), None));
        assert_eq!(ra.five_hour.as_ref().map(|w| w.used_pct.0), Some(100.0));
        let limits = latest_limits(&records, "sys").unwrap();
        assert_eq!(limits.updated_at, "2026-10-07T11:00:00.000Z");
        assert!(limits.five_hour.is_none() && limits.seven_day.is_some());
        std::fs::write(dir.join(format!("{a}.json")), r#"{"sessionId":"11111111-2222-3333-4444-555555555555","at":"2026-10-07T10:00:00.000Z","deniedCount":3,"deniedTools":["Bash","Edit","bad tool"],"compactingSince":"2026-10-07T09:59:00.000Z"}"#).unwrap();
        let hooks = read_hooks(&dir, now);
        let h = hooks.iter().find(|h| h.session_id == a).unwrap();
        assert_eq!((h.denied_count, h.denied_tools.as_slice()), (3.0, &["Bash".to_owned(), "Edit".to_owned()][..]));
        assert_eq!(h.compact_trigger, Some(CompactTrigger::Auto));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
