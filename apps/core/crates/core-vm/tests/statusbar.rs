use core_store::extra::PlanLimits;
use core_vm::derive::header::LimitLevel;
use core_vm::derive::statusbar::{cell_ids, status_bar, CellId, Metric, QuotaSource, StatusBarInput, UpdateInfo};
use serde_json::json;

const NOW: f64 = 1_800_000_000_000.0;

fn limits(updated_ms: f64, five: f64, seven: f64) -> PlanLimits {
    let iso = |ms: f64| {
        let secs = (ms / 1000.0) as i64;
        let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + i64::from(m <= 2);
        format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", rem / 3600, rem % 3600 / 60, rem % 60)
    };
    serde_json::from_value(json!({
        "updatedAt": iso(updated_ms),
        "fiveHour": { "usedPct": five, "resetsAt": iso(NOW + 3_600_000.0) },
        "sevenDay": { "usedPct": seven, "resetsAt": iso(NOW + 86_400_000.0) }
    }))
    .expect("limits")
}

fn base<'a>(claude: Option<&'a PlanLimits>, codex: Option<&'a PlanLimits>) -> StatusBarInput<'a> {
    StatusBarInput { quota: QuotaSource { claude, codex, full_at_of: None }, now_ms: NOW, locale: "en", ram_bytes: Metric::default(), terminals: Metric::default(), ports: Metric::default(), machines: Metric::default(), update: None }
}

#[test]
fn every_cell_shows_in_the_fixed_order_when_all_data_is_there() {
    let c = limits(NOW - 60_000.0, 40.0, 10.0);
    let x = limits(NOW - 60_000.0, 95.0, 50.0);
    let update = UpdateInfo { version: Some("1.2.3".into()), ready: true };
    let mut input = base(Some(&c), Some(&x));
    input.ram_bytes = Metric::fresh(1.5 * 1024.0 * 1024.0 * 1024.0);
    input.terminals = Metric::fresh(7);
    input.ports = Metric::fresh(3);
    input.machines = Metric::fresh(2);
    input.update = Some(&update);
    let cells = status_bar(&input);
    assert_eq!(cell_ids(&cells), [CellId::Claude, CellId::Codex, CellId::Ram, CellId::Terminals, CellId::Ports, CellId::Machines, CellId::Update]);
    assert_eq!(cells[0].tone, Some(LimitLevel::Ok));
    assert_eq!(cells[1].tone, Some(LimitLevel::Critical));
    assert_eq!(cells[0].windows.len(), 2);
    assert_eq!(cells[2].text.as_deref(), Some("1.5 GB"));
    assert_eq!((cells[3].count, cells[4].count, cells[5].count), (Some(7), Some(3), Some(2)));
    assert_eq!((cells[6].text.as_deref(), cells[6].ready), (Some("1.2.3"), Some(true)));
    assert!(cells.iter().all(|c| !c.stale));
}

#[test]
fn cell_hidden_when_no_data() {
    assert!(status_bar(&base(None, None)).is_empty());
    let c = limits(NOW, 10.0, 10.0);
    let only_claude = status_bar(&base(Some(&c), None));
    assert_eq!(cell_ids(&only_claude), [CellId::Claude]);
    let mut input = base(None, None);
    input.machines = Metric::fresh(0);
    input.terminals = Metric::fresh(0);
    input.ram_bytes = Metric::fresh(f64::NAN);
    assert_eq!(cell_ids(&status_bar(&input)), [CellId::Terminals]);
    let no_windows: PlanLimits = serde_json::from_value(json!({ "updatedAt": "2026-12-16T00:00:00.000Z" })).expect("limits");
    assert!(status_bar(&base(Some(&no_windows), None)).is_empty());
}

#[test]
fn quota_goes_stale_after_thirty_minutes_and_other_cells_carry_their_own_flag() {
    let old = limits(NOW - 31.0 * 60_000.0, 20.0, 20.0);
    let fresh = limits(NOW - 29.0 * 60_000.0, 20.0, 20.0);
    let cells = status_bar(&base(Some(&old), Some(&fresh)));
    assert_eq!(cells.iter().map(|c| c.stale).collect::<Vec<_>>(), [true, false]);
    let mut input = base(None, None);
    input.ram_bytes = Metric::stale(512.0 * 1024.0 * 1024.0);
    input.ports = Metric::stale(1);
    input.machines = Metric::fresh(1);
    let cells = status_bar(&input);
    assert_eq!(cells.iter().map(|c| (c.id, c.stale)).collect::<Vec<_>>(), [(CellId::Ram, true), (CellId::Ports, true), (CellId::Machines, false)]);
    assert_eq!(cells[0].text.as_deref(), Some("512 MB"));
}

#[test]
fn full_forecast_raises_the_tone_and_json_omits_empty_fields() {
    let c = limits(NOW, 50.0, 10.0);
    let soon = |_: core_vm::derive::quota::QuotaAgentId, key: core_vm::derive::quota::QuotaKey, _: Option<f64>| (key.as_str() == "5h").then_some(NOW + 1_000.0);
    let mut input = base(Some(&c), None);
    input.quota.full_at_of = Some(&soon);
    let cells = status_bar(&input);
    assert_eq!(cells[0].tone, Some(LimitLevel::Warn));
    let v = serde_json::to_value(&cells[0]).expect("json");
    assert!(v.get("count").is_none() && v.get("text").is_none() && v.get("ready").is_none());
    assert_eq!(v["id"], "claude");
    let mut counts = base(None, None);
    counts.terminals = Metric::fresh(2);
    let v = serde_json::to_value(&status_bar(&counts)[0]).expect("json");
    assert!(v.get("windows").is_none() && v["count"] == 2);
}
