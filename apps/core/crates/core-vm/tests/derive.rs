mod vm_common;

use core_store::extra::SessionRecord;
use core_store::model::Provider;
use core_store::MonitorSnapshot;
use core_vm::derive::attention::format_usd;
use core_vm::derive::groups::{sort_sessions, SessionSort};
use core_vm::derive::header::{HeaderSlice, LimitKey, LimitLevel};
use core_vm::derive::local::FixedZone;
use core_vm::derive::pricing::{estimate_cost, price_of, Tokens};
use core_vm::derive::recap::{recap_csv, Recap, RecapTokens};
use core_vm::derive::usage::{select_day, toggle_series, SeriesKey};
use core_vm::entities::parse_ms;
use core_vm::frame::Changes;
use core_vm::state::MonitorState;
use serde_json::json;
use vm_common::terminal;

fn state_with(over: serde_json::Value) -> MonitorState {
    let snap: MonitorSnapshot = serde_json::from_value(vm_common::snapshot(over)["payload"].clone()).unwrap();
    let mut s = MonitorState::default();
    s.hydrate(&snap, &mut Changes::default());
    s
}

#[test]
fn header_slice_counts_groups_and_reads_limits() {
    let now = parse_ms("2026-11-03T10:10:00.000Z") as i64;
    let s = state_with(json!({
        "terminals": [
            terminal("w", json!({ "status": "waiting" })),
            terminal("r", json!({ "status": "working" })),
            terminal("e", json!({ "status": "error" })),
            terminal("old", json!({ "status": "stale", "endedAt": "2026-10-01T10:00:00.000Z" })),
            terminal("new", json!({ "status": "stale", "endedAt": "2026-11-03T09:00:00.000Z" }))
        ],
        "limits": { "updatedAt": "2026-11-03T10:00:00.000Z", "fiveHour": { "usedPct": 60, "forecast": { "pctPerHour": 40, "fullAt": "2026-11-03T11:00:00.000Z", "beforeReset": true } } },
        "codexLimits": { "updatedAt": "2026-11-03T10:00:00.000Z", "sevenDay": { "usedPct": 85 } }
    }));
    let h = HeaderSlice::derive(&s, now, &FixedZone(0));
    assert_eq!((h.needs, h.running, h.idle, h.ended), (1, 1, 1, 1));
    let w = h.worst.unwrap();
    assert_eq!((w.provider, w.key, w.left, w.level), (Provider::Codex, LimitKey::SevenDay, 15, LimitLevel::Warn));
    assert!(!h.worst_stale);
    let r = h.risk.unwrap();
    assert_eq!((r.provider, r.key, r.full_at_ms), (Provider::Claude, LimitKey::FiveHour, parse_ms("2026-11-03T11:00:00.000Z") as i64));
    let later = HeaderSlice::derive(&s, now + 60 * 60_000, &FixedZone(0));
    assert!(later.risk.is_none());
    assert!(later.worst_stale);
}

#[test]
fn session_sort_reads_stored_value_and_sorts_by_name() {
    assert_eq!(SessionSort::read(Some("name")), SessionSort::Name);
    assert_eq!(SessionSort::read(Some("bogus")), SessionSort::Activity);
    assert_eq!(SessionSort::read(None), SessionSort::Activity);
    let list: Vec<core_store::TerminalSession> = ["sess-10", "Sess-9", "đa", "Db"]
        .iter()
        .map(|t| serde_json::from_value(json!({ "id": t, "title": t, "status": "idle" })).unwrap())
        .collect();
    let ids: Vec<&str> = sort_sessions(&list, SessionSort::Name, &Default::default()).iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["đa", "Db", "Sess-9", "sess-10"]);
}

#[test]
fn pricing_matches_list_prices() {
    let t = Tokens { input: 1_000_000.0, output: 1_000_000.0, cache_write5m: 0.0, cache_write1h: 1_000_000.0, cache_read: 1_000_000.0 };
    assert_eq!(estimate_cost(&t, "claude-opus-5-5", false), Some(4.0 + 20.0 + 8.0 + 0.2));
    assert!((estimate_cost(&t, "claude-opus-5-5[1m]", true).unwrap() - (8.0 + 40.0 + 16.0 + 0.4)).abs() < 1e-9);
    assert_eq!(price_of("CLAUDE-HAIKU-4-5-20251001").map(|p| p.input), Some(1.0));
    assert!(price_of("claude-opus-45").is_none());
    assert!(estimate_cost(&t, "gpt-5", false).is_none());
    assert_eq!(format_usd(0.004), "<$0.01");
    assert_eq!(format_usd(3.456), "$3.46");
    assert_eq!(format_usd(12.34), "$12.3");
}

#[test]
fn usage_helpers_follow_the_store() {
    assert_eq!(toggle_series(&[SeriesKey::CacheRead], SeriesKey::CacheRead), Vec::<SeriesKey>::new());
    assert_eq!(toggle_series(&[], SeriesKey::Output), vec![SeriesKey::Output]);
    let three = [SeriesKey::Input, SeriesKey::Output, SeriesKey::CacheWrite];
    assert_eq!(toggle_series(&three, SeriesKey::CacheRead), three.to_vec());
    assert_eq!(select_day(None, Some("2026-12-08"), "2026-12-03", "2026-12-09").as_deref(), Some("2026-12-08"));
    assert_eq!(select_day(Some("2026-12-08"), Some("2026-12-08"), "2026-12-03", "2026-12-09"), None);
    assert_eq!(select_day(None, Some("2020-01-01"), "2026-12-03", "2026-12-09"), None);
}

#[test]
fn recap_csv_quotes_cells_and_neutralises_formulas() {
    let r: SessionRecord = serde_json::from_value(json!({
        "id": "s1", "title": "=SUM(A1)", "endedAt": "2026-10-28T10:00:00.000Z", "inputTokens": 5, "outputTokens": 6,
        "cacheReadTokens": 7, "subagents": 1, "cwd": "D:/a,b", "costUsd": 0.12345, "workingMs": 90000
    }))
    .unwrap();
    let recap = Recap {
        day: "2026-10-28".into(),
        days: vec!["2026-10-28".into()],
        per_day: vec![],
        tokens: RecapTokens::default(),
        cost: 0.0,
        models: vec![],
        projects: vec![],
        ended: vec![r],
        time: None,
        sessions_seen: None,
        response: None,
    };
    let csv = recap_csv(&recap);
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1], "'=SUM(A1),\"D:/a,b\",,,,2026-10-28T10:00:00.000Z,5,6,7,1,,0.1235,2,");
}
